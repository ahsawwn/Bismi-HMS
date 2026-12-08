use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::db;
use crate::models::patient::CreatePatient;
use crate::models::shift::CloseShift;
use crate::services::{patient_service, shift_service};

fn test_db_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("bismi-admin-delete-{nanos}.db"))
}

fn new_patient(path: &Path) -> i64 {
    patient_service::create_or_find(
        path,
        CreatePatient {
            name: "Delete me".into(),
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
    .expect("patient")
    .id
}

#[test]
fn admin_deletes_invoiced_visit_and_keeps_invoice_sequence() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let shift = shift_service::open(
        &path,
        crate::models::shift::OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-11-29".into(),
            opened_by: Some("admin".into()),
            opening_cash_paise: 0,
        },
    )
    .expect("shift");
    let visit = create(
        &path,
        CreateVisit {
            shift_id: shift.id,
            patient_id: new_patient(&path),
            doctor_id: None,
            notes: None,
        },
    )
    .expect("visit");
    let invoiced = set_status(
        &path,
        visit.id,
        SetVisitStatus {
            status: "completed".into(),
        },
        Some("cashier"),
    )
    .expect("invoice");
    assert!(invoiced.invoice_number.is_some());
    shift_service::close(
        &path,
        CloseShift {
            shift_id: shift.id,
            actual_cash_paise: 0,
            notes: None,
            otp_code: None,
            qr_code: None,
        },
        &crate::models::user::SessionUser::test(crate::models::role::RoleProfile::Admin, None),
        crate::services::lan_guard::loopback(),
    )
    .expect("close shift");

    assert_eq!(
        delete_visit(&path, visit.id, "reception")
            .err()
            .map(|error| error.code()),
        Some("INVOICE_ALREADY_ISSUED")
    );
    assert!(delete_visit_as_admin(&path, visit.id, "admin").expect("admin delete"));

    let connection = db::open(&path).expect("open");
    let visits: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM visits WHERE id = ?1",
            [visit.id],
            |row| row.get(0),
        )
        .expect("visit count");
    assert_eq!(visits, 0);
    let last_seq: i64 = connection
        .query_row(
            "SELECT last_seq FROM invoice_sequences WHERE business_date = '2026-11-29'",
            [],
            |row| row.get(0),
        )
        .expect("invoice sequence preserved");
    assert_eq!(last_seq, 1);
    drop(connection);
    std::fs::remove_file(path).ok();
}
