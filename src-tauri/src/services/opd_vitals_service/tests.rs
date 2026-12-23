use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::user::Role;

fn setup() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-opd-vitals-test-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    let today = attendance_service::today();
    db::open(&path)
        .expect("open")
        .execute_batch(&format!(
            "INSERT INTO doctors (id, name) VALUES (1, 'Dr Ayesha');
             INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '{today}'), (2, 'morning', '2026-01-01');
             INSERT INTO patients (id, name) VALUES (401, 'Repeat Patient');
             INSERT INTO visits (id, shift_id, patient_name, patient_id, doctor_id, status) VALUES
               (1, 1, 'Today Patient', 401, 1, 'open'), (2, 2, 'Old Patient', 401, 1, 'open'),
               (3, 1, 'Cancelled Patient', 401, 1, 'cancelled');
             INSERT INTO visits (id, shift_id, patient_name, patient_id, doctor_id, status, visit_type, home_visit_scheduled_at) VALUES
               (4, 2, 'Home Visit Patient', 401, 1, 'open', 'home_visit', '{today} 10:00:00'),
               (5, 2, 'Future Home Visit Patient', 401, 1, 'open', 'home_visit', '2027-01-01 10:00:00');
             INSERT INTO users (id, username, display_name, password_hash, role) VALUES
               (2, 'sana', 'Nurse Sana', 'x', 'nurse');
             INSERT INTO lab_tests (id, code, name) VALUES (901, 'T_CBC', 'Test CBC'), (902, 'T_HB', 'Test Hb'), (903, 'T_ALT', 'Test ALT');
             INSERT INTO lab_profiles (id, name) VALUES (901, 'Test Liver');
             INSERT INTO lab_orders (id, visit_id, status) VALUES (1, 1, 'ordered'), (2, 1, 'cancelled');
             INSERT INTO lab_order_items (lab_order_id, lab_test_id, ordered_via_profile_id) VALUES
               (1, 901, NULL), (1, 903, 901), (1, 903, 901), (2, 902, NULL);"
        ))
        .expect("seed");
    path
}

fn nurse() -> SessionUser {
    SessionUser::test_as(2, "sana", "Nurse Sana", Role::Nurse, None)
}

fn admin() -> SessionUser {
    SessionUser::test_as(1, "admin", "Admin", Role::Admin, None)
}

fn reading() -> VitalsInput {
    VitalsInput {
        bp_systolic: Some(120),
        bp_diastolic: Some(80),
        pulse_bpm: Some(76),
        temperature_c: Some(37.0),
        spo2: Some(98),
        weight_kg: Some(72.0),
        ..VitalsInput::default()
    }
}

#[test]
fn records_vitals_for_todays_visit_only() {
    let path = setup();
    let saved = record(&path, &nurse(), 1, reading()).expect("record");
    assert_eq!(saved.visit_id, 1);
    assert_eq!(saved.recorded_by_name, "Nurse Sana");
    let old = record(&path, &nurse(), 2, reading()).unwrap_err();
    assert_eq!(old.code(), "VISIT_NOT_TODAY");
    let cancelled = record(&path, &nurse(), 3, reading()).unwrap_err();
    assert_eq!(cancelled.code(), "VISIT_CANCELLED");
    let empty = record(&path, &nurse(), 1, VitalsInput::default()).unwrap_err();
    assert_eq!(empty.code(), "VITALS_REQUIRED");

    let queue = today_queue(&path).expect("queue");
    assert_eq!(queue.len(), 1, "cancelled and other days are left out");
    assert_eq!(queue[0].vitals_count, 1);
    assert!(queue[0].last_vitals_at.is_some());
}

#[test]
fn home_visit_vitals_are_gated_on_the_scheduled_date_not_the_booking_shift() {
    let path = setup();
    // Visit 4's shift business_date is 2026-01-01 (stale), but its home visit
    // is scheduled for today — the scheduled date must win for a home visit.
    let today = record(&path, &nurse(), 4, reading()).expect("today's home visit");
    assert_eq!(today.visit_id, 4);
    // Visit 5 is scheduled for a future date — still refused, same as any
    // other day that isn't today.
    let future = record(&path, &nurse(), 5, reading()).unwrap_err();
    assert_eq!(future.code(), "VISIT_NOT_TODAY");
}

#[test]
fn a_row_needs_an_admission_or_a_visit() {
    let path = setup();
    let refused = db::open(&path)
        .expect("open")
        .execute("INSERT INTO patient_vitals (recorded_by, pulse_bpm) VALUES (2, 70)", []);
    assert!(refused.is_err());
}

#[test]
fn prescription_prints_this_visits_vitals_and_tests_by_setting() {
    let path = setup();
    let connection = db::open(&path).expect("open");
    assert_eq!(print::for_prescription(&connection, 1).expect("none"), None);
    record(&path, &nurse(), 1, reading()).expect("record");
    let line = print::for_prescription(&connection, 1).expect("line").expect("some");
    assert!(line.starts_with("Vitals ("), "{line}");
    assert!(line.ends_with("— BP 120/80 · Pulse 76 · Temp 98.6°F · SpO2 98% · Wt 72 kg"), "{line}");
    assert_eq!(
        print::advised_tests(&connection, 1).expect("tests"),
        vec!["Test CBC".to_owned(), "Test Liver (Profile)".to_owned()]
    );
    connection
        .execute_batch(
            "UPDATE settings SET value = 'false' WHERE key IN
               ('prescription.show_vitals', 'prescription.show_advised_tests')",
        )
        .expect("toggle");
    assert_eq!(print::for_prescription(&connection, 1).expect("off"), None);
    assert!(print::advised_tests(&connection, 1).expect("off").is_empty());
}

#[test]
fn patient_history_spans_every_visit_newest_first() {
    let path = setup();
    record(&path, &nurse(), 1, reading()).expect("today's reading");
    db::open(&path)
        .expect("open")
        .execute(
            "INSERT INTO patient_vitals (visit_id, recorded_by, pulse_bpm, recorded_at)
             VALUES (2, 2, 60, '2026-01-01 08:00:00')",
            [],
        )
        .expect("backdated reading");

    let history = list_for_patient(&path, &admin(), 401).expect("history");
    assert_eq!(history.len(), 2, "both visits of this patient");
    assert_eq!(history[0].visit_id, 1, "today's reading is newest");
    assert_eq!(history[1].pulse_bpm, Some(60));

    let other_patient = list_for_patient(&path, &admin(), 999).expect("no readings");
    assert!(other_patient.is_empty());
}

#[test]
fn only_taken_readings_print() {
    let path = setup();
    record(&path, &nurse(), 1, VitalsInput { pulse_bpm: Some(90), ..VitalsInput::default() }).expect("record");
    let connection = db::open(&path).expect("open");
    let line = print::for_prescription(&connection, 1).expect("line").expect("some");
    assert!(line.ends_with("— Pulse 90"), "{line}");
}
