use std::path::{Path, PathBuf};

use super::print::{PRINT_APPROVED, PRINT_PENDING, PRINT_REJECTED};
use super::*;
use crate::db::repositories::patient_repo;
use crate::models::lab::{
    CreateLabOrder, CreateLabTest, RecordLabResult, RefuseLabItem, SetLabOrderStatus,
};
use crate::models::patient::CreatePatient;
use crate::models::print_request::{PrintRequest, RejectPrintRequest, RequestPrint};
use crate::models::shift::OpenShift;
use crate::models::visit::CreateVisit;
use crate::services::{lab_service, print_request_service, shift_service, visit_service};

const ADMIN: i64 = 1;
const DESK_A: i64 = 2;
const DESK_B: i64 = 3;
const DESK_GONE: i64 = 4;
const LAB_A: i64 = 5;
const LAB_B: i64 = 6;

fn user(id: i64) -> SessionUser {
    let (name, role) = match id {
        ADMIN => ("boss", Role::Admin),
        DESK_A => ("desk", Role::Reception),
        _ => ("laba", Role::Lab),
    };
    SessionUser::test_as(id, name, name, role, None)
}

struct Lab {
    path: PathBuf,
    bus: EventBus,
    visit_id: i64,
}

impl Drop for Lab {
    fn drop(&mut self) {
        std::fs::remove_file(&self.path).ok();
    }
}

impl Lab {
    fn new() -> Self {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("bismi-lab-notify-{unique}.db"));
        db::run_migrations(&path).expect("migrations");
        db::open(&path)
            .expect("open")
            .execute_batch(
                "INSERT INTO users (id, username, display_name, password_hash, role) VALUES \
                 (1, 'boss', 'Boss', 'h', 'admin'), (2, 'desk', 'Desk', 'h', 'reception'), \
                 (3, 'deskb', 'Desk B', 'h', 'reception'), (4, 'gone', 'Gone', 'h', 'reception'), \
                 (5, 'laba', 'Lab A', 'h', 'lab'), (6, 'labb', 'Lab B', 'h', 'lab'), \
                 (7, 'doc', 'Doc', 'h', 'doctor'); \
                 UPDATE users SET active = 0 WHERE id = 4;",
            )
            .expect("users");
        let patient =
            patient_repo::create(&db::open(&path).expect("open"), &patient()).expect("patient");
        let shift = shift_service::open(
            &path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let visit = CreateVisit {
            shift_id: shift.id,
            patient_id: patient.id,
            doctor_id: None,
            notes: None,
        };
        let visit_id = visit_service::create(&path, visit).expect("visit").id;
        Self {
            path,
            bus: EventBus::new(),
            visit_id,
        }
    }

    fn order(&self, tests: usize) -> LabOrder {
        let test_ids = (0..tests)
            .map(|index| {
                let test = CreateLabTest {
                    name: format!("Test {index} {:?}", std::time::Instant::now()),
                    price_paise: 100,
                    ..Default::default()
                };
                lab_service::create_test(&self.path, test).expect("test").id
            })
            .collect();
        let input = CreateLabOrder {
            visit_id: self.visit_id,
            test_ids,
            profile_ids: Vec::new(),
            notes: None,
        };
        lab_service::create_order_for(&self.path, &self.bus, input, &user(ADMIN)).expect("order")
    }

    /// A single numeric test ("ALT") whose resolved range carries a critical
    /// high bound of 100.
    fn order_with_critical_test(&self) -> LabOrder {
        use crate::models::lab::LabReferenceRange;
        let test = CreateLabTest {
            name: format!("ALT {:?}", std::time::Instant::now()),
            price_paise: 100,
            result_type: "numeric".into(),
            ranges: vec![LabReferenceRange {
                id: 0,
                lab_test_id: 0,
                gender: None,
                age_min_months: None,
                age_max_months: None,
                min_value: Some(7.0),
                max_value: Some(55.0),
                critical_low: None,
                critical_high: Some(100.0),
                text_range: None,
                unit: None,
                notes: None,
                sort_order: 0,
            }],
            ..Default::default()
        };
        let test_id = lab_service::create_test(&self.path, test).expect("test").id;
        let input = CreateLabOrder {
            visit_id: self.visit_id,
            test_ids: vec![test_id],
            profile_ids: Vec::new(),
            notes: None,
        };
        lab_service::create_order_for(&self.path, &self.bus, input, &user(ADMIN)).expect("order")
    }

    fn result(&self, item: &LabOrderItem, value: &str) {
        let input = RecordLabResult {
            result_value: Some(value.into()),
            result_notes: None,
            manual_override: false,
            manual_reason: None,
        };
        lab_service::record_result_for(&self.path, &self.bus, item.id, input, &user(LAB_A))
            .expect("result");
    }

    fn refuse(&self, item: &LabOrderItem) {
        let input = RefuseLabItem {
            reason: "Sample haemolysed".into(),
        };
        lab_service::refuse_item_for(&self.path, &self.bus, item.id, input, &user(LAB_A))
            .expect("refuse");
    }

    fn status(&self, order: &LabOrder, status: &str) {
        let input = SetLabOrderStatus {
            status: status.into(),
        };
        lab_service::set_order_status_for(&self.path, &self.bus, order.id, input, &user(LAB_A))
            .expect("status");
    }

    fn ask(&self, order: &LabOrder, by: i64) -> PrintRequest {
        let input = RequestPrint {
            visit_id: self.visit_id,
            lab_order_id: Some(order.id),
            kind: "lab_report".into(),
        };
        print_request_service::request(&self.path, &self.bus, input, &user(by)).expect("request")
    }

    /// `(user, title, body, unread)` of one kind, oldest first.
    fn rows(&self, kind: &str) -> Vec<(i64, String, String, bool)> {
        let connection = db::open(&self.path).expect("open");
        let mut statement = connection
            .prepare(
                "SELECT user_id, title, body, read_at IS NULL FROM notification_queue \
                 WHERE kind = ?1 ORDER BY id",
            )
            .expect("prepare");
        statement
            .query_map([kind], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .expect("query")
            .collect::<Result<Vec<_>, _>>()
            .expect("rows")
    }

    fn told(&self, kind: &str) -> Vec<i64> {
        let mut ids: Vec<i64> = self.rows(kind).into_iter().map(|row| row.0).collect();
        ids.sort_unstable();
        ids
    }

    fn unread(&self, kind: &str) -> usize {
        self.rows(kind).into_iter().filter(|row| row.3).count()
    }
}

fn patient() -> CreatePatient {
    CreatePatient {
        name: "Ayesha".into(),
        phone: Some("03001234567".into()),
        alt_phone: None,
        cnic: None,
        cnic_reason: Some("Not available".into()),
        gender: None,
        date_of_birth: None,
        age_years: None,
        address: None,
        blood_group: None,
        allergies: None,
        chronic_conditions: None,
        notes: None,
    }
}

#[test]
fn a_new_order_alerts_each_lab_user_once_whatever_the_test_count() {
    let lab = Lab::new();
    let mut receiver = lab.bus.subscribe();
    lab.order(3);
    let rows = lab.rows(ORDER_NEW);
    assert_eq!(lab.told(ORDER_NEW), vec![LAB_A, LAB_B]);
    assert_eq!(rows[0].1, "New lab order · Ayesha");
    assert_eq!(
        rows[0].2,
        format!("3 tests · Visit #{}", lab.visit_id),
        "a walk-in without a token names the visit"
    );
    let pushed = receiver.try_recv().expect("broadcast");
    assert!(pushed.is_for(LAB_A) || pushed.is_for(LAB_B));
    lab.order(1);
    assert_eq!(lab.told(ORDER_NEW).len(), 4, "one per order");
}

#[test]
fn reception_hears_once_at_completion_and_never_before() {
    let lab = Lab::new();
    let order = lab.order(2);
    lab.result(&order.items[0], "12");
    lab.refuse(&order.items[1]);
    assert!(lab.rows(REPORT_READY).is_empty(), "still open");

    lab.status(&order, "completed");
    assert_eq!(lab.told(REPORT_READY), vec![ADMIN, DESK_A, DESK_B]);
    assert!(!lab.told(REPORT_READY).contains(&DESK_GONE));
    let body = &lab.rows(REPORT_READY)[0].2;
    assert!(
        body.contains("1 test ·"),
        "a refusal is not a result: {body}"
    );
    assert_eq!(lab.unread(ORDER_NEW), 0, "the queue alert is done with");

    // A retried completion, a correction and a reopen do not repeat it.
    lab.status(&order, "completed");
    lab.result(&order.items[0], "13");
    lab.status(&order, "in_progress");
    lab.status(&order, "completed");
    assert_eq!(lab.rows(REPORT_READY).len(), 3);
}

#[test]
fn refused_unfinished_and_cancelled_orders_stay_silent() {
    let lab = Lab::new();
    let refused = lab.order(1);
    lab.refuse(&refused.items[0]);
    lab.status(&refused, "completed");

    let cancelled = lab.order(1);
    lab.result(&cancelled.items[0], "5");
    lab.status(&cancelled, "cancelled");
    assert!(lab.rows(REPORT_READY).is_empty());

    // Completed too early: reception hears when the last result arrives.
    let early = lab.order(2);
    lab.result(&early.items[0], "5");
    lab.status(&early, "completed");
    assert!(lab.rows(REPORT_READY).is_empty());
    lab.result(&early.items[1], "6");
    assert_eq!(lab.rows(REPORT_READY).len(), 3);
}

#[test]
fn a_print_request_alerts_the_lab_and_the_decision_alerts_the_requester() {
    let lab = Lab::new();
    let order = lab.order(1);
    lab.result(&order.items[0], "5");
    lab.status(&order, "completed");

    let first = lab.ask(&order, DESK_A);
    assert_eq!(lab.ask(&order, DESK_A).id, first.id);
    assert_eq!(lab.told(PRINT_PENDING), vec![LAB_A, LAB_B]);

    let reason = RejectPrintRequest {
        reason: "Sample haemolysed".into(),
    };
    print_request_service::reject(&lab.path, &lab.bus, first.id, reason, &user(LAB_A))
        .expect("reject");
    assert_eq!(lab.told(PRINT_REJECTED), vec![DESK_A]);
    assert!(lab.rows(PRINT_REJECTED)[0].2.contains("Sample haemolysed"));
    assert_eq!(lab.unread(PRINT_PENDING), 0);

    let second = lab.ask(&order, DESK_A);
    print_request_service::approve(&lab.path, &lab.bus, second.id, &user(LAB_A)).expect("approve");
    assert_eq!(lab.told(PRINT_APPROVED), vec![DESK_A]);

    assert_eq!(lab.unread(REPORT_READY), 3);
    print_request_service::mark_printed(&lab.path, second.id, &user(DESK_A)).expect("printed");
    assert_eq!(lab.unread(REPORT_READY), 0, "nobody needs to print it now");
}

#[test]
fn a_report_the_lab_sent_itself_is_announced_to_reception() {
    let lab = Lab::new();
    let order = lab.order(1);
    let sent = lab.ask(&order, LAB_A);
    assert_eq!(lab.told(PRINT_PENDING), vec![LAB_B], "not to the sender");
    print_request_service::approve(&lab.path, &lab.bus, sent.id, &user(LAB_A)).expect("approve");
    assert_eq!(lab.told(PRINT_APPROVED), vec![ADMIN, DESK_A, DESK_B]);
}

#[test]
fn a_failed_notification_does_not_fail_the_order() {
    let lab = Lab::new();
    db::open(Path::new(&lab.path))
        .expect("open")
        .execute_batch("ALTER TABLE notification_queue RENAME TO gone")
        .expect("rename");
    assert_eq!(lab.order(1).status, "ordered");
}

const DOCTOR: i64 = 7;

/// Links login 7 to a doctor and makes that doctor the visit's.
fn with_visit_doctor(lab: &Lab) {
    let connection = db::open(&lab.path).expect("open");
    connection
        .execute("INSERT INTO doctors (name) VALUES ('Dr Doc')", [])
        .expect("doctor");
    let doctor_id = connection.last_insert_rowid();
    connection
        .execute(
            "UPDATE users SET doctor_id = ?1 WHERE id = ?2",
            [doctor_id, DOCTOR],
        )
        .expect("link");
    connection
        .execute(
            "UPDATE visits SET doctor_id = ?1 WHERE id = ?2",
            [doctor_id, lab.visit_id],
        )
        .expect("visit doctor");
}

#[test]
fn the_visits_doctor_hears_once_when_results_are_ready() {
    let lab = Lab::new();
    with_visit_doctor(&lab);
    let order = lab.order(2);
    lab.result(&order.items[0], "12");
    lab.result(&order.items[1], "7");
    assert!(lab.rows(RESULTS_FOR_DOCTOR).is_empty(), "still open");

    lab.status(&order, "completed");
    let rows = lab.rows(RESULTS_FOR_DOCTOR);
    assert_eq!(lab.told(RESULTS_FOR_DOCTOR), vec![DOCTOR]);
    assert_eq!(rows[0].1, "Lab results ready · Ayesha");
    assert_eq!(rows[0].2, "2 tests complete · tap to view");
    let payload: String = db::open(&lab.path)
        .expect("open")
        .query_row(
            "SELECT payload FROM notification_queue WHERE kind = ?1",
            [RESULTS_FOR_DOCTOR],
            |r| r.get(0),
        )
        .expect("payload");
    let payload: serde_json::Value = serde_json::from_str(&payload).expect("json");
    assert_eq!(payload["visit_id"], lab.visit_id);
    assert_eq!(payload["lab_order_id"], order.id);

    lab.status(&order, "in_progress");
    lab.status(&order, "completed");
    assert_eq!(lab.rows(RESULTS_FOR_DOCTOR).len(), 1, "once per order");
}

#[test]
fn a_doctor_who_completes_the_order_is_not_told() {
    let lab = Lab::new();
    with_visit_doctor(&lab);
    let order = lab.order(1);
    lab.result(&order.items[0], "12");
    let doctor = SessionUser::test_as(DOCTOR, "doc", "doc", Role::Doctor, None);
    let input = SetLabOrderStatus {
        status: "completed".into(),
    };
    lab_service::set_order_status_for(&lab.path, &lab.bus, order.id, input, &doctor)
        .expect("status");
    assert!(lab.rows(RESULTS_FOR_DOCTOR).is_empty());
    assert_eq!(
        lab.told(REPORT_READY),
        vec![ADMIN, DESK_A, DESK_B],
        "reception still is"
    );
}

#[test]
fn a_visit_without_a_doctor_tells_no_doctor() {
    let lab = Lab::new();
    let order = lab.order(1);
    lab.result(&order.items[0], "12");
    lab.status(&order, "completed");
    assert!(lab.rows(RESULTS_FOR_DOCTOR).is_empty());
}

#[test]
fn critical_result_notifies_the_visits_doctor_once() {
    let lab = Lab::new();
    with_visit_doctor(&lab);
    let order = lab.order_with_critical_test();
    lab.result(&order.items[0], "120"); // above critical_high = 100
    assert!(lab.rows(CRITICAL_VALUE).is_empty(), "still open");

    lab.status(&order, "completed");
    assert_eq!(lab.told(CRITICAL_VALUE), vec![DOCTOR]);
    let payload: String = db::open(&lab.path)
        .expect("open")
        .query_row(
            "SELECT payload FROM notification_queue WHERE kind = ?1",
            [CRITICAL_VALUE],
            |r| r.get(0),
        )
        .expect("payload");
    let payload: serde_json::Value = serde_json::from_str(&payload).expect("json");
    assert_eq!(payload["visit_id"], lab.visit_id);
    assert_eq!(payload["lab_order_id"], order.id);
    assert_eq!(payload["lab_order_item_id"], order.items[0].id);

    // Re-saving the same result, or flipping status again, must not re-notify.
    lab.result(&order.items[0], "120");
    lab.status(&order, "in_progress");
    lab.status(&order, "completed");
    assert_eq!(lab.rows(CRITICAL_VALUE).len(), 1, "once per item");
}

#[test]
fn a_non_critical_result_never_queues_a_critical_notification() {
    let lab = Lab::new();
    with_visit_doctor(&lab);
    let order = lab.order_with_critical_test();
    lab.result(&order.items[0], "40"); // inside both the normal and critical bounds
    lab.status(&order, "completed");
    assert!(lab.rows(CRITICAL_VALUE).is_empty());
    assert_eq!(lab.told(RESULTS_FOR_DOCTOR), vec![DOCTOR], "still ready, just not critical");
}
