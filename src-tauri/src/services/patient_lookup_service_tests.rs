use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::db::repositories::settings_repo;
use crate::models::user::Role;

fn setup() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-lookup-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    // Two doctors with accounts; patient 10 saw doctor 1 then has an open
    // visit with doctor 2 today; patient 20 only ever saw doctor 2.
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO doctors (id, name) VALUES (1, 'Dr Ayesha'), (2, 'Dr Kamran'); \
             INSERT INTO users (id, username, display_name, password_hash, role, doctor_id) VALUES \
             (1, 'ayesha', 'Dr Ayesha', 'h', 'doctor', 1), (2, 'kamran', 'Dr Kamran', 'h', 'doctor', 2); \
             INSERT INTO patients (id, name, cnic, allergies) VALUES \
             (10, 'Sara Khan', '35202-1234567-1', 'Penicillin'), (20, 'Omar Ali', NULL, NULL); \
             INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '2026-12-01'); \
             INSERT INTO visits (id, shift_id, patient_id, doctor_id, status, patient_name) VALUES \
             (100, 1, 10, 1, 'completed', 'Sara Khan'), (101, 1, 10, 2, 'open', 'Sara Khan'), (200, 1, 20, 2, 'completed', 'Omar Ali'); \
             INSERT INTO consultations (visit_id, doctor_id, diagnosis) VALUES (100, 1, 'Migraine');",
        )
        .expect("seed");
    path
}

fn ayesha() -> SessionUser {
    SessionUser::test_as(1, "ayesha", "Dr Ayesha", Role::Doctor, Some(1))
}

#[test]
fn blank_query_lists_patients_this_doctor_consulted() {
    let path = setup();
    let cards = lookup_patients(&path, &ayesha(), " ").expect("recent");
    assert_eq!(
        cards.iter().map(|card| card.patient.id).collect::<Vec<_>>(),
        vec![10]
    );
    // The newest visit is with Dr Kamran, so that name is shown.
    assert_eq!(cards[0].last_doctor_name.as_deref(), Some("Dr Kamran"));
    std::fs::remove_file(path).ok();
}

#[test]
fn doctors_find_any_patient_unless_the_setting_is_off() {
    let path = setup();
    let cards = lookup_patients(&path, &ayesha(), "Omar").expect("search");
    assert_eq!(cards.len(), 1);
    assert!(get_patient_lookup(&path, &ayesha(), 20).is_ok());

    let connection = db::open(&path).expect("open");
    settings_repo::set(&connection, "clinical.doctors_see_all_patients", "false").expect("off");
    assert!(lookup_patients(&path, &ayesha(), "Omar")
        .expect("search")
        .is_empty());
    assert!(get_patient_lookup(&path, &ayesha(), 20).is_err());
    std::fs::remove_file(path).ok();
}

#[test]
fn open_visit_with_another_doctor_names_who_to_call() {
    let path = setup();
    let lookup = get_patient_lookup(&path, &ayesha(), 10).expect("lookup");
    assert_eq!(lookup.patient.allergies.as_deref(), Some("Penicillin"));
    let visit = lookup.other_doctor_visit.expect("other doctor");
    assert_eq!((visit.visit_id, visit.doctor_user_id), (101, 2));

    let kamran = SessionUser::test_as(2, "kamran", "Dr Kamran", Role::Doctor, Some(2));
    let own = get_patient_lookup(&path, &kamran, 10).expect("own visit");
    assert!(own.other_doctor_visit.is_none());
    std::fs::remove_file(path).ok();
}
