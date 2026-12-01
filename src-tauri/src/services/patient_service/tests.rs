use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::patient::DeskPatient;

fn test_db_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("bismi-patient-test-{nanos}.db"))
}

fn desk(path: &Path, patient: CreatePatient) -> Result<Patient, AppError> {
    let actor = SessionUser::test(Role::Reception, None);
    create_from_desk(path, &actor, DeskPatient { patient, allow_shared_phone: false })
}

fn sample(name: &str, phone: Option<&str>) -> CreatePatient {
    CreatePatient {
        name: name.into(),
        phone: phone.map(str::to_owned),
        alt_phone: None,
        cnic: None,
        cnic_reason: None,
        gender: Some("female".into()),
        date_of_birth: None,
        age_years: Some(32),
        address: None,
        blood_group: None,
        allergies: None,
        chronic_conditions: None,
        notes: None,
    }
}

#[test]
fn deduplicates_by_phone_but_allows_duplicate_names_without_phone() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let first = create_or_find(&path, sample("Ayesha", Some("0300-1234567"))).expect("first");
    let second =
        create_or_find(&path, sample("Ayesha Khan", Some("03001234567"))).expect("second");
    assert_eq!(first.id, second.id);

    let no_phone_one = create_or_find(&path, sample("Unknown", None)).expect("no phone one");
    let no_phone_two = create_or_find(&path, sample("Unknown", None)).expect("no phone two");
    assert_ne!(no_phone_one.id, no_phone_two.id);
    assert_eq!(list(&path).expect("list").len(), 3);
    assert_eq!(search(&path, "Ayesha").expect("search").len(), 1);
    std::fs::remove_file(path).ok();
}

fn with_cnic(mut patient: CreatePatient, cnic: &str) -> CreatePatient {
    patient.cnic = Some(cnic.into());
    patient.cnic_reason = None;
    patient
}

#[test]
fn cnic_is_required_unless_a_walk_in_reason_is_given() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let error = desk(&path, sample("Ayesha", None)).expect_err("missing cnic");
    assert_eq!(error.code(), "VALIDATION_ERROR");

    let mut walk_in = sample("Unknown", None);
    walk_in.cnic_reason = Some(WALK_IN_REASON.into());
    let created = desk(&path, walk_in).expect("walk-in");
    assert_eq!(created.cnic_reason.as_deref(), Some(WALK_IN_REASON));

    let bad = with_cnic(sample("Bad CNIC", None), "12345-123456-1");
    assert!(desk(&path, bad).is_err());
    std::fs::remove_file(path).ok();
}

#[test]
fn deduplicates_by_cnic_and_reports_conflicting_ids_without_merging() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let first = desk(
        &path,
        with_cnic(sample("Ayesha", Some("0300-1111111")), "12345-1234567-1"),
    )
    .expect("first");
    let again = create_or_find(
        &path,
        with_cnic(sample("Ayesha Khan", None), "12345-1234567-1"),
    )
    .expect("cnic match");
    assert_eq!(first.id, again.id);

    let other = desk(
        &path,
        with_cnic(sample("Other", Some("0300-2222222")), "99999-9999999-9"),
    )
    .expect("second patient");
    let conflicting = desk(
        &path,
        with_cnic(sample("Merged?", Some("0300-1111111")), "99999-9999999-9"),
    )
    .expect_err("two different records");
    assert_eq!(conflicting.code(), "PATIENT_CONFLICT");
    assert_eq!(
        conflicting.patient_ids(),
        Some(vec![first.id, other.id].as_slice())
    );
    assert_eq!(list(&path).expect("list").len(), 2);
    std::fs::remove_file(path).ok();
}
