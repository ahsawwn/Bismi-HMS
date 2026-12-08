use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::db::repositories::patient_repo;
use crate::models::patient::CreatePatient;
use crate::models::shift::OpenShift;
use crate::models::user::Role;
use crate::models::visit::CreateVisit;
use crate::services::{shift_service, visit_service};

fn test_db_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("bismi-print-test-{nanos}.db"))
}

fn actor(role: Role) -> SessionUser {
    SessionUser::test(role, None)
}

fn seed_visit(path: &Path) -> i64 {
    db::run_migrations(path).expect("migrations");
    let patient = patient_repo::create(
        &db::open(path).expect("connection"),
        &CreatePatient {
            name: "Ayesha".into(),
            phone: None,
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
        },
    )
    .expect("patient");
    let shift = shift_service::open(
        path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-11-26".into(),
            opened_by: None,
            opening_cash_paise: 0,
        },
    )
    .expect("shift");
    visit_service::create(
        path,
        CreateVisit {
            shift_id: shift.id,
            patient_id: patient.id,
            doctor_id: None,
            notes: None,
        },
    )
    .expect("visit")
    .id
}

fn ask(path: &Path, visit_id: i64, kind: &str) -> PrintRequest {
    request(
        path,
        &crate::services::events::EventBus::new(),
        RequestPrint {
            visit_id,
            lab_order_id: None,
            kind: kind.into(),
        },
        &actor(Role::Reception),
    )
    .expect("request")
}

#[test]
fn prescriptions_auto_approve_and_lab_reports_wait_with_dedup() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    let rx = ask(&path, visit, "prescription");
    assert_eq!(rx.status, "approved");
    assert_eq!(rx.patient_name, "Ayesha");

    let first = ask(&path, visit, "lab_report");
    let again = ask(&path, visit, "lab_report");
    assert_eq!(first.status, "pending");
    assert_eq!(first.id, again.id);
    assert_eq!(list_pending(&path).expect("list").len(), 1);

    let bad = request(
        &path,
        &crate::services::events::EventBus::new(),
        RequestPrint {
            visit_id: visit,
            lab_order_id: None,
            kind: "x".into(),
        },
        &actor(Role::Admin),
    );
    assert!(matches!(bad, Err(AppError::Validation(_))));
}

#[test]
fn reception_inbox_only_contains_released_work() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    let rx = ask(&path, visit, "prescription");
    let report = ask(&path, visit, "lab_report");
    assert_eq!(list_inbox(&path).expect("inbox").len(), 1);
    assert!(ensure_printable(&report).is_err());

    let released = approve(
        &path,
        &crate::services::events::EventBus::new(),
        report.id,
        &actor(Role::Lab),
    )
    .expect("approve");
    assert!(ensure_printable(&released).is_ok());
    mark_printed(&path, rx.id, &actor(Role::Reception)).expect("printed");
    let inbox = list_inbox(&path).expect("inbox");
    assert_eq!(inbox.len(), 2);
    assert!(inbox
        .iter()
        .any(|item| item.id == rx.id && item.printed_at.is_some()));
    std::fs::remove_file(path).ok();
}

#[test]
fn released_prescription_pdf_is_generated_for_the_inbox() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    let rx = ask(&path, visit, "prescription");
    let bytes = crate::services::report_service::print_request_bytes(&path, rx.id).expect("pdf");
    assert!(bytes.starts_with(b"%PDF"));
    std::fs::remove_file(path).ok();
}

#[test]
fn save_clinical_pdf_writes_only_released_clinical_jobs() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    let rx = ask(&path, visit, "prescription");
    let destination = path.with_extension("pdf");
    crate::services::print_delivery::save_clinical_pdf(&path, rx.id, &destination, None)
        .expect("save A4 PDF");
    let bytes = std::fs::read(&destination).expect("saved bytes");
    assert!(bytes.starts_with(b"%PDF"));

    let pending = ask(&path, visit, "lab_report");
    let pending_path = path.with_extension("pending.pdf");
    let rendered = || Some(b"%PDF-1.7 rendered".to_vec());
    let save = crate::services::print_delivery::save_clinical_pdf;
    let blocked = save(&path, pending.id, &pending_path, rendered());
    assert_eq!(
        blocked.err().map(|error| error.code()),
        Some("PRINT_REQUEST_NOT_APPROVED")
    );
    assert!(!pending_path.exists());

    // A rendered lab report or prescription is written as it is; anything that
    // is not a PDF is refused.
    approve(&path, &EventBus::new(), pending.id, &actor(Role::Lab)).expect("approve");
    save(&path, pending.id, &destination, rendered()).expect("rendered report");
    assert_eq!(std::fs::read(&destination).ok(), rendered());
    save(&path, rx.id, &destination, rendered()).expect("rendered prescription");
    assert_eq!(std::fs::read(&destination).ok(), rendered());
    assert!(matches!(
        save(&path, pending.id, &pending_path, Some(b"<html>".to_vec())),
        Err(AppError::Validation(_))
    ));
    assert!(!pending_path.exists());

    let invoice = ask(&path, visit, "invoice");
    let invoice_path = path.with_extension("invoice.pdf");
    let invalid = save(&path, invoice.id, &invoice_path, None);
    assert!(matches!(invalid, Err(AppError::Validation(_))));
    assert!(!invoice_path.exists());

    std::fs::remove_file(destination).ok();
    std::fs::remove_file(path).ok();
}

#[test]
fn clinical_roles_cannot_request_another_departments_print() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    let doctor_packet = request(
        &path,
        &crate::services::events::EventBus::new(),
        RequestPrint {
            visit_id: visit,
            lab_order_id: None,
            kind: "packet".into(),
        },
        &actor(Role::Doctor),
    );
    assert!(matches!(doctor_packet, Err(AppError::Domain { .. })));
    let lab_prescription = request(
        &path,
        &crate::services::events::EventBus::new(),
        RequestPrint {
            visit_id: visit,
            lab_order_id: None,
            kind: "prescription".into(),
        },
        &actor(Role::Lab),
    );
    assert!(matches!(lab_prescription, Err(AppError::Domain { .. })));
    std::fs::remove_file(path).ok();
}

#[test]
fn lab_report_request_rejects_an_order_from_another_visit() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    let connection = db::open(&path).expect("connection");
    let (shift_id, patient_id): (i64, i64) = connection
        .query_row(
            "SELECT shift_id, patient_id FROM visits WHERE id = ?1",
            [visit],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("visit owner");
    let other_visit = visit_service::create(
        &path,
        CreateVisit {
            shift_id,
            patient_id,
            doctor_id: None,
            notes: None,
        },
    )
    .expect("other visit")
    .id;
    connection
        .execute(
            "INSERT INTO lab_orders (visit_id, notes) VALUES (?1, NULL)",
            [other_visit],
        )
        .expect("lab order");
    let order_id = connection.last_insert_rowid();

    let mismatched = request(
        &path,
        &crate::services::events::EventBus::new(),
        RequestPrint {
            visit_id: visit,
            lab_order_id: Some(order_id),
            kind: "lab_report".into(),
        },
        &actor(Role::Lab),
    );
    assert!(matches!(mismatched, Err(AppError::Validation(_))));

    let missing = request(
        &path,
        &crate::services::events::EventBus::new(),
        RequestPrint {
            visit_id: visit,
            lab_order_id: Some(999_999),
            kind: "lab_report".into(),
        },
        &actor(Role::Lab),
    );
    assert!(matches!(missing, Err(AppError::NotFound(_))));
    std::fs::remove_file(path).ok();
}

#[test]
fn approval_flow_enforces_state_and_reason() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    let lab = actor(Role::Lab);
    let pending = ask(&path, visit, "packet");
    assert!(mark_printed(&path, pending.id, &actor(Role::Reception)).is_err());

    let short = reject(
        &path,
        &crate::services::events::EventBus::new(),
        pending.id,
        RejectPrintRequest {
            reason: "no".into(),
        },
        &lab,
    );
    assert!(matches!(short, Err(AppError::Validation(_))));

    let approved = approve(
        &path,
        &crate::services::events::EventBus::new(),
        pending.id,
        &lab,
    )
    .expect("approve");
    assert_eq!(approved.status, "approved");
    assert!(approve(
        &path,
        &crate::services::events::EventBus::new(),
        pending.id,
        &lab
    )
    .is_err());
    let printed = mark_printed(&path, pending.id, &actor(Role::Reception)).expect("printed");
    assert_eq!(printed.status, "printed");

    let other = ask(&path, visit, "lab_report");
    let rejected = reject(
        &path,
        &crate::services::events::EventBus::new(),
        other.id,
        RejectPrintRequest {
            reason: "Results not verified".into(),
        },
        &lab,
    )
    .expect("reject");
    assert_eq!(rejected.reason.as_deref(), Some("Results not verified"));
    assert!(list_pending(&path).expect("list").is_empty());
}

#[path = "print_request_service_ready_tests.rs"]
mod ready;
