use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::user::{Role, SessionUser};
use crate::services::patient_lookup_service;

fn setup() -> (PathBuf, String) {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-today-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    let conn = db::open(&path).expect("open");
    let today = dashboard_repo::local_today(&conn).expect("today");
    // Patient 10 came last month and is due back today; today they have an
    // open visit with a Rs 500 fee, Rs 200 paid in cash. Patient 20 is a
    // second follow-up who has not arrived.
    conn.execute_batch(&format!(
        "INSERT INTO doctors (id, name) VALUES (1, 'Dr Ayesha'); \
         INSERT INTO patients (id, name, phone) VALUES (10, 'Sara Khan', '0300-1234567'), (20, 'Omar Ali', NULL); \
         INSERT INTO shifts (id, shift_type, business_date, opened_by, closed_at) VALUES \
           (1, 'morning', '2026-11-01', 'desk', datetime('now')); \
         INSERT INTO shifts (id, shift_type, business_date, opened_by) VALUES (2, 'morning', '{today}', 'desk'); \
         INSERT INTO visits (id, shift_id, patient_id, doctor_id, status, patient_name) VALUES \
           (100, 1, 10, 1, 'completed', 'Sara Khan'), (200, 1, 20, 1, 'completed', 'Omar Ali'), \
           (101, 2, 10, 1, 'open', 'Sara Khan'); \
         INSERT INTO consultations (visit_id, doctor_id, diagnosis, follow_up_on) VALUES \
           (100, 1, 'Migraine', '{today}'), (200, 1, '', '{today}'); \
         INSERT INTO prescriptions (visit_id, doctor_id, complaints, follow_up_on) VALUES (200, 1, 'Cough', '{today}'); \
         INSERT INTO visit_tokens (visit_id, doctor_id, token_number, business_date) VALUES (101, 1, 1, '{today}'); \
         INSERT INTO visit_charges (id, visit_id, category, description, amount_paise) VALUES \
           (1, 101, 'doctor_fee', 'Consultation', 50000); \
         INSERT INTO payments (charge_id, shift_id, amount_paise, method) VALUES (1, 2, 20000, 'cash'); \
         INSERT INTO lab_tests (id, name, code, price_paise, active) VALUES (905, 'Test CBC', 'TCBCX', 80000, 1); \
         INSERT INTO lab_orders (id, visit_id, status) VALUES (7, 101, 'ordered'); \
         INSERT INTO lab_order_items (lab_order_id, lab_test_id) VALUES (7, 905);"
    ))
    .expect("seed");
    (path, today)
}

#[test]
fn summary_adds_up_the_day() {
    let (path, _) = setup();
    let summary = admin_summary(&path).expect("summary");
    assert_eq!(summary.shifts.len(), 1);
    assert_eq!(summary.revenue_by_method.get("cash"), Some(&20000));
    assert_eq!(summary.revenue_total_paise, 20000);
    assert_eq!((summary.patients_today, summary.tokens_issued, summary.tokens_waiting), (1, 1, 1));
    assert_eq!((summary.outstanding_paise, summary.outstanding_patients), (30000, 1));
    assert_eq!((summary.unpaid_visits_today, summary.unpaid_today_paise), (1, 30000));
    assert_eq!(summary.appointments_today, 2);
    assert_eq!(summary.alerts.lab_pending, 1);
    let kinds: Vec<_> = summary.activity.iter().map(|e| e.kind.as_str()).collect();
    assert!(kinds.contains(&"payment") && kinds.contains(&"visit"));
}

#[test]
fn appointments_list_one_row_per_visit_with_arrival() {
    let (path, today) = setup();
    let rows = appointments_for_date(&path, Some(&today)).expect("appointments");
    assert_eq!(rows.len(), 2);
    let sara = rows.iter().find(|r| r.visit_id == 100).expect("sara");
    assert!(sara.arrived);
    assert_eq!(sara.reason.as_deref(), Some("Migraine"));
    let omar = rows.iter().find(|r| r.visit_id == 200).expect("omar");
    assert!(!omar.arrived);
    assert_eq!(omar.reason.as_deref(), Some("Cough"));
    assert!(appointments_for_date(&path, Some("12/08/2026")).is_err());
}

#[test]
fn frequent_tests_count_this_month() {
    let (path, _) = setup();
    let rows = frequent_lab_tests(&path).expect("frequent");
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].lab_test_id, rows[0].order_count), (905, 1));
}

#[test]
fn reception_lookup_lists_recent_and_open_visit() {
    let (path, _) = setup();
    let desk = SessionUser::test_as(3, "desk", "Desk", Role::Reception, None);
    let cards = patient_lookup_service::lookup_patients(&path, &desk, "").expect("recent");
    assert_eq!(cards.len(), 2);
    let lookup = patient_lookup_service::get_patient_lookup(&path, &desk, 10).expect("lookup");
    assert_eq!(lookup.open_visit.map(|v| v.visit_id), Some(101));
    assert!(lookup.other_doctor_visit.is_none());
}
