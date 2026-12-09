use std::path::PathBuf;

use chrono::NaiveDateTime;

use super::receipt;
use super::turnaround::{self, due_after, format_reporting_time, slowest_hours};
use super::*;
use crate::db::repositories::walkin_lab_repo::TurnaroundRow;
use crate::models::lab::CreateLabTest;
use crate::models::patient::{CreatePatient, DeskPatient};
use crate::models::shift::OpenShift;

fn at(value: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M").expect("time")
}

fn row(hours: Option<i64>, category: &str) -> TurnaroundRow {
    TurnaroundRow { turnaround_hours: hours, category: Some(category.into()) }
}

#[test]
fn the_slowest_test_decides_and_a_test_override_beats_its_category() {
    let connection = rusqlite::Connection::open_in_memory().expect("db");
    connection.execute("CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT)", []).expect("table");
    let settings = turnaround::settings(&connection)
        .expect("defaults");
    assert_eq!(slowest_hours(&[], &settings), 24, "no tests: default");
    assert_eq!(slowest_hours(&[row(None, "hematology"), row(None, "Biochemistry")], &settings), 4);
    assert_eq!(slowest_hours(&[row(None, "urinalysis")], &settings), 4);
    assert_eq!(slowest_hours(&[row(None, "Haematology")], &settings), 2);
    assert_eq!(slowest_hours(&[row(None, "radiology")], &settings), 24, "unknown: default");
    assert_eq!(slowest_hours(&[row(Some(1), "microbiology")], &settings), 1);
    assert_eq!(slowest_hours(&[row(Some(6), "hematology"), row(None, "hematology")], &settings), 6);
}

#[test]
fn the_buffer_is_added_and_the_time_rounded_up_to_a_quarter_hour() {
    // 4 h + 10% = 4 h 24 m → 18:46 → 19:00
    assert_eq!(due_after(at("2026-12-09 14:22"), 4, 10), at("2026-12-09 19:00"));
    // 2 h + 10% = 2 h 12 m → 16:12 → 16:15
    assert_eq!(due_after(at("2026-12-09 14:00"), 2, 10), at("2026-12-09 16:15"));
    // Already on a quarter hour stays put.
    assert_eq!(due_after(at("2026-12-09 14:00"), 1, 0), at("2026-12-09 15:00"));
    // 24 h + 10% crosses midnight.
    assert_eq!(due_after(at("2026-12-09 14:22"), 24, 10), at("2026-12-10 17:00"));
}

#[test]
fn the_reporting_time_reads_like_people_say_it() {
    let now = at("2026-12-09 14:22");
    assert_eq!(format_reporting_time(at("2026-12-09 18:30"), now), "Today, 6:30 PM");
    assert_eq!(format_reporting_time(at("2026-12-10 11:00"), now), "Tomorrow, 11:00 AM");
    assert_eq!(format_reporting_time(at("2026-12-12 14:00"), now), "Sat 12-Dec, 2:00 PM");
    assert_eq!(format_reporting_time(at("2026-12-18 09:00"), now), "18-Dec-2026");
}

struct Desk {
    path: PathBuf,
    tests: Vec<i64>,
}

impl Drop for Desk {
    fn drop(&mut self) {
        std::fs::remove_file(&self.path).ok();
    }
}

impl Desk {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("bismi-walkin-{}.db", uuid::Uuid::new_v4()));
        db::run_migrations(&path).expect("migrations");
        let shift = OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-12-09".into(),
            opened_by: Some("tester".into()),
            opening_cash_paise: 0,
        };
        shift_service::open(&path, shift).expect("shift");
        let mut tests = Vec::new();
        for (name, category, price) in
            [("CBC Profile", "Hematology", 120_000), ("FBS", "Biochemistry", 30_000), ("HbA1c", "Biochemistry", 120_000)]
        {
            let input = CreateLabTest {
                name: name.into(),
                category: Some(category.into()),
                price_paise: price,
                ..Default::default()
            };
            tests.push(lab_service::create_test(&path, input).expect("test").id);
        }
        Self { path, tests }
    }

    fn walk_in(&self, payment: Option<WalkinPayment>) -> Result<WalkinLabResult, AppError> {
        let patient = CreatePatient {
            name: "Muhammad Abdullah".into(),
            phone: Some("0300-1234567".into()),
            alt_phone: None,
            cnic: Some("42101-1234567-1".into()),
            cnic_reason: None,
            gender: Some("male".into()),
            date_of_birth: None,
            age_years: Some(34),
            address: None,
            blood_group: None,
            allergies: None,
            chronic_conditions: None,
            notes: None,
        };
        let input = CreateWalkinLab {
            patient_id: None,
            new_patient: Some(DeskPatient { patient, allow_shared_phone: false }),
            allow_second_visit: false,
            test_ids: self.tests.clone(),
            profile_ids: Vec::new(),
            payment,
            notes: None,
        };
        create(&self.path, &EventBus::new(), &SessionUser::test(Role::Reception, None), input)
    }
}

fn cash(amount_paise: i64) -> Option<WalkinPayment> {
    Some(WalkinPayment { amount_paise, method: "cash".into(), reference: None })
}

#[test]
fn a_paid_walk_in_has_no_doctor_no_token_and_a_receipt() {
    let desk = Desk::new();
    let result = desk.walk_in(cash(270_000)).expect("walk-in");
    assert_eq!((result.total_paise, result.paid_paise, result.balance_paise), (270_000, 270_000, 0));
    let connection = db::open(&desk.path).expect("db");
    let (kind, doctor): (String, Option<i64>) = connection
        .query_row("SELECT visit_type, doctor_id FROM visits WHERE id = ?1", [result.visit_id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .expect("visit");
    assert_eq!((kind.as_str(), doctor), ("walkin_lab", None));
    let tokens: i64 = connection
        .query_row("SELECT COUNT(*) FROM visit_tokens WHERE visit_id = ?1", [result.visit_id], |r| r.get(0))
        .expect("tokens");
    assert_eq!(tokens, 0, "walk-in lab never joins the doctor queue");

    let paid = NaiveDateTime::parse_from_str(&result.reporting_at, turnaround::LOCAL_FORMAT).expect("due");
    let slip = receipt::model_at(&connection, result.visit_id, paid).expect("receipt");
    assert_eq!(slip.items.len(), 3);
    assert_eq!(slip.payment_method.as_deref(), Some("Cash"));
    assert_eq!(slip.reporting_at, result.reporting_at, "a reprint keeps the stamped time");
    let text = String::from_utf8_lossy(&receipt::escpos(&slip, Default::default(), Some("ahsawwn · ahsawwn.com"))).into_owned();
    for wanted in ["LAB WALK-IN RECEIPT", "CBC Profile", "HbA1c", "PAID (Cash)", "RESULTS READY", "42101-1234567-1"] {
        assert!(text.contains(wanted), "{wanted} missing from {text}");
    }
    assert!(!text.contains("BALANCE"));
    assert!(text.contains("ahsawwn - ahsawwn.com"), "credit keeps to ASCII");
    let pdf = receipt::bytes(&desk.path, result.visit_id).expect("pdf");
    assert!(pdf.starts_with(b"%PDF"));
    crate::reports::pdf::keep_sample("walkin_lab_receipt_80mm", &pdf);
}

#[test]
fn a_part_payment_prints_the_balance() {
    let desk = Desk::new();
    let result = desk.walk_in(cash(150_000)).expect("walk-in");
    assert_eq!(result.balance_paise, 120_000);
    let slip = receipt::data(&desk.path, result.visit_id).expect("receipt");
    let text = String::from_utf8_lossy(&receipt::escpos(&slip, Default::default(), None)).into_owned();
    assert!(text.contains("BALANCE") && text.contains("before collecting"), "{text}");
    crate::reports::pdf::keep_sample(
        "walkin_lab_receipt_80mm_partial",
        &receipt::bytes(&desk.path, result.visit_id).expect("pdf"),
    );
}

#[test]
fn overpaying_saves_nothing() {
    let desk = Desk::new();
    let error = desk.walk_in(cash(300_000)).expect_err("too much");
    assert_eq!(error.code(), "AMOUNT_EXCEEDS_BALANCE");
    let visits: i64 = db::open(&desk.path)
        .expect("db")
        .query_row("SELECT COUNT(*) FROM visits", [], |r| r.get(0))
        .expect("count");
    assert_eq!(visits, 0);
}

#[test]
fn only_known_visit_types_are_stored() {
    let desk = Desk::new();
    let result = desk.walk_in(None).expect("walk-in");
    let connection = db::open(&desk.path).expect("db");
    let refused = connection.execute("UPDATE visits SET visit_type = 'spa' WHERE id = ?1", [result.visit_id]);
    assert!(refused.is_err());
}
