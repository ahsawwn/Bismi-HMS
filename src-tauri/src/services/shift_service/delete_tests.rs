use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::shift::OpenShift;
use crate::models::patient::CreatePatient;
use crate::models::visit::CreateVisit;
use crate::services::patient_service;

fn test_db_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("bismi-shift-delete-{nanos}.db"))
}

fn open_shift(path: &Path) -> Shift {
    open(
        path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-11-29".into(),
            opened_by: Some("admin".into()),
            opening_cash_paise: 0,
        },
    )
    .expect("shift")
}

fn new_patient(path: &Path) -> i64 {
    patient_service::create_or_find(
        path,
        CreatePatient {
            name: "Shift delete test".into(),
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
fn admin_deletes_an_empty_open_shift() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let shift = open_shift(&path);

    assert!(delete(&path, shift.id, "admin").expect("delete"));
    assert!(active(&path).expect("active").is_none());
    std::fs::remove_file(path).ok();
}

#[test]
fn shift_with_records_is_kept() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let shift = open_shift(&path);
    super::super::visit_service::create(
        &path,
        CreateVisit {
            shift_id: shift.id,
            patient_id: new_patient(&path),
            doctor_id: None,
            notes: None,
        },
    )
    .expect("visit");

    assert_eq!(
        delete(&path, shift.id, "admin")
            .err()
            .map(|error| error.code()),
        Some("SHIFT_HAS_RECORDS")
    );
    assert!(active(&path).expect("active").is_some());
    std::fs::remove_file(path).ok();
}
