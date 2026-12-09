use std::path::PathBuf;

use super::*;
use crate::models::lab::CreateLabTest;
use crate::models::patient::CreatePatient;
use crate::models::shift::OpenShift;
use crate::services::{print_request_service, shift_service};

const PHONE: &str = "0300-1234567";

struct Lab {
    path: PathBuf,
    test: i64,
}

impl Drop for Lab {
    fn drop(&mut self) {
        std::fs::remove_file(&self.path).ok();
    }
}

impl Lab {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("bismi-intake-{}.db", uuid::Uuid::new_v4()));
        db::run_migrations(&path).expect("migrations");
        let shift = OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-12-02".into(),
            opened_by: None,
            opening_cash_paise: 0,
        };
        shift_service::open(&path, shift).expect("shift");
        let test = CreateLabTest {
            name: "Intake test".into(),
            price_paise: 100,
            ..Default::default()
        };
        let test = lab_service::create_test(&path, test).expect("test").id;
        Self { path, test }
    }

    fn intake(&self, name: &str, same: Option<i64>, shared: bool) -> Result<LabIntakeResult, AppError> {
        let patient = CreatePatient {
            name: name.into(),
            phone: Some(PHONE.into()),
            alt_phone: None,
            cnic: None,
            cnic_reason: None,
            gender: None,
            date_of_birth: None,
            age_years: None,
            address: None,
            blood_group: None,
            allergies: None,
            chronic_conditions: None,
            notes: None,
        };
        let input = NewLabIntake {
            patient,
            existing_patient_id: same,
            allow_shared_phone: shared,
            test_ids: vec![self.test],
            profile_ids: Vec::new(),
            notes: None,
        };
        let actor = SessionUser::test(Role::Lab, None);
        create(&self.path, &EventBus::new(), &actor, input)
    }

    fn count(&self, table: &str) -> i64 {
        let sql = format!("SELECT COUNT(*) FROM {table}");
        let connection = db::open(&self.path).expect("open");
        connection.query_row(&sql, [], |row| row.get(0)).expect("count")
    }
}

#[test]
fn an_intake_reaches_the_reception_inbox() {
    let lab = Lab::new();
    let result = lab.intake("Walk In", None, false).expect("intake");
    let inbox = print_request_service::list_inbox(&lab.path).expect("inbox");
    assert_eq!(inbox.len(), 1);
    assert_eq!(inbox[0].id, result.handoff_id);
    assert_eq!(inbox[0].kind, "billing_handoff");
    assert_eq!(inbox[0].visit_id, result.visit_id);
}

#[test]
fn a_shared_phone_saves_nothing_until_it_is_answered() {
    let lab = Lab::new();
    let mother = lab.intake("Mother", None, false).expect("first").patient_id;
    let error = lab.intake("Child", None, false).expect_err("must ask");
    assert_eq!(error.code(), "PHONE_IN_USE");
    assert_eq!(error.patient_ids(), Some([mother].as_slice()));
    assert_eq!((lab.count("patients"), lab.count("visits")), (1, 1));

    let same = lab.intake("Mother", Some(mother), false).expect("same person");
    assert_eq!(same.patient_id, mother);
    let child = lab.intake("Child", None, true).expect("different person");
    assert_ne!(child.patient_id, mother);
    assert_eq!((lab.count("patients"), lab.count("print_requests")), (2, 3));
}

#[test]
fn a_failed_intake_leaves_no_patient_behind() {
    let mut lab = Lab::new();
    lab.test = 999_999;
    lab.intake("Walk In", None, false).expect_err("unknown test");
    assert_eq!((lab.count("patients"), lab.count("visits")), (0, 0));
}

#[test]
fn an_intake_is_a_walk_in_with_a_reporting_time_and_an_unpaid_receipt() {
    let lab = Lab::new();
    let result = lab.intake("Walk In", None, false).expect("intake");
    assert!(!result.reporting_time.is_empty());
    let connection = db::open(&lab.path).expect("open");
    let (kind, due): (String, Option<String>) = connection
        .query_row(
            "SELECT v.visit_type, o.report_due_at FROM visits v JOIN lab_orders o ON o.visit_id = v.id \
             WHERE v.id = ?1",
            [result.visit_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("visit");
    assert_eq!(kind, "walkin_lab");
    assert_eq!(due.as_deref(), Some(result.reporting_at.as_str()));
    // Reception prints the receipt after collecting; before that it shows the balance.
    let receipt = crate::services::walkin_lab_service::receipt::data(&lab.path, result.visit_id)
        .expect("receipt");
    assert_eq!((receipt.paid_paise, receipt.balance_paise), (0, 100));
    assert_eq!(receipt.reporting_at, result.reporting_at);
}
