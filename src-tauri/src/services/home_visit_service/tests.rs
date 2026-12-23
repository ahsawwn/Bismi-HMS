use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::db;
use crate::models::doctor::CreateDoctor;
use crate::models::patient::CreatePatient;
use crate::models::shift::OpenShift;
use crate::services::{doctor_service, patient_service, shift_service, task_service};

fn test_db() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    std::env::temp_dir().join(format!("bismi-home-visit-{nanos}.db"))
}

fn reception() -> SessionUser {
    SessionUser::test(Role::Reception, None)
}

fn setup() -> (PathBuf, EventBus, i64) {
    let path = test_db();
    db::run_migrations(&path).expect("migrations");
    let shift = shift_service::open(
        &path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-12-16".into(),
            opened_by: Some("reception".into()),
            opening_cash_paise: 0,
        },
    )
    .expect("shift");
    let _ = shift;
    let patient_id = patient_service::create_or_find(
        &path,
        CreatePatient {
            name: "Home Visit Patient".into(),
            phone: None,
            alt_phone: None,
            cnic: None,
            cnic_reason: Some(patient_service::WALK_IN_REASON.into()),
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
    .id;
    (path, EventBus::new(), patient_id)
}

fn doctor(db_path: &std::path::Path, home_visit_enabled: bool) -> i64 {
    let doctor = doctor_service::create(
        db_path,
        CreateDoctor {
            name: "Dr Ayesha".into(),
            specialty: None,
            default_fee_paise: 50_000,
            specialty_detail: None,
        },
    )
    .expect("doctor");
    if home_visit_enabled {
        db::open(db_path)
            .expect("open")
            .execute("UPDATE doctors SET home_visit_enabled = 1 WHERE id = ?1", [doctor.id])
            .expect("enable");
    }
    doctor.id
}

fn nurse(db_path: &std::path::Path) -> i64 {
    db::open(db_path)
        .expect("open")
        .execute_batch(
            "INSERT INTO wards (id, name, ward_type) VALUES (1, 'General', 'general');
             INSERT INTO staff (id, name, role, assigned_ward_id) VALUES (1, 'Nurse Sana', 'nurse', 1);
             INSERT INTO users (id, username, display_name, password_hash, role, staff_id)
               VALUES (10, 'sana', 'Nurse Sana', 'x', 'nurse', 1);",
        )
        .expect("seed nurse");
    1
}

#[test]
fn doctor_only_home_visit_gets_no_token_and_a_task_for_the_doctor() {
    let (path, events, patient_id) = setup();
    let doctor_id = doctor(&path, true);
    let result = schedule(
        &path,
        &events,
        &reception(),
        ScheduleHomeVisit {
            patient_id: Some(patient_id),
            new_patient: None,
            doctor_id: Some(doctor_id),
            nurse_staff_id: None,
            address: "House 12, Street 4, Lahore".into(),
            scheduled_at: "2026-12-17 10:00:00".into(),
            charge_paise: 200_000,
            notes: None,
        },
    )
    .expect("scheduled");
    assert!(result.doctor_task_id.is_none(), "doctor has no active login in this test");
    assert!(result.nurse_task_id.is_none());

    let connection = db::open(&path).expect("open");
    let (visit_type, doctor_col, nurse_col, address, charge): (String, Option<i64>, Option<i64>, Option<String>, i64) =
        connection
            .query_row(
                "SELECT visit_type, doctor_id, home_visit_nurse_id, home_visit_address, home_visit_charge_paise
                   FROM visits WHERE id = ?1",
                [result.visit_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
            )
            .expect("visit row");
    assert_eq!(visit_type, "home_visit");
    assert_eq!(doctor_col, Some(doctor_id));
    assert_eq!(nurse_col, None);
    assert_eq!(address.as_deref(), Some("House 12, Street 4, Lahore"));
    assert_eq!(charge, 200_000);
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*) FROM visit_tokens WHERE visit_id = ?1", [result.visit_id], |r| r.get::<_, i64>(0))
            .expect("token count"),
        0,
        "a home visit never gets a queue token"
    );
    let charge_row: (String, i64) = connection
        .query_row(
            "SELECT category, amount_paise FROM visit_charges WHERE visit_id = ?1",
            [result.visit_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("charge row");
    assert_eq!(charge_row, ("doctor_fee".into(), 200_000));
    std::fs::remove_file(path).ok();
}

#[test]
fn nurse_only_home_visit_leaves_doctor_null_and_charges_other() {
    let (path, events, patient_id) = setup();
    let nurse_staff_id = nurse(&path);
    let result = schedule(
        &path,
        &events,
        &reception(),
        ScheduleHomeVisit {
            patient_id: Some(patient_id),
            new_patient: None,
            doctor_id: None,
            nurse_staff_id: Some(nurse_staff_id),
            address: "House 9".into(),
            scheduled_at: "2026-12-17 11:00:00".into(),
            charge_paise: 100_000,
            notes: None,
        },
    )
    .expect("scheduled");
    assert!(result.nurse_task_id.is_some(), "the nurse has an active login");

    let connection = db::open(&path).expect("open");
    let (doctor_col, nurse_col): (Option<i64>, Option<i64>) = connection
        .query_row(
            "SELECT doctor_id, home_visit_nurse_id FROM visits WHERE id = ?1",
            [result.visit_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("visit row");
    assert_eq!(doctor_col, None);
    assert_eq!(nurse_col, Some(nurse_staff_id));
    let category: String = connection
        .query_row("SELECT category FROM visit_charges WHERE visit_id = ?1", [result.visit_id], |row| row.get(0))
        .expect("charge row");
    assert_eq!(category, "other");

    let mut sana = SessionUser::test_as(10, "sana", "Nurse Sana", Role::Nurse, None);
    sana.staff_id = Some(nurse_staff_id);
    let my_tasks = task_service::list_my_tasks(&path, &sana).expect("tasks");
    assert_eq!(my_tasks.open.len(), 1);
    assert!(my_tasks.open[0].title.starts_with("Home visit · Home Visit Patient"));
    std::fs::remove_file(path).ok();
}

#[test]
fn neither_doctor_nor_nurse_is_refused() {
    let (path, events, patient_id) = setup();
    let error = schedule(
        &path,
        &events,
        &reception(),
        ScheduleHomeVisit {
            patient_id: Some(patient_id),
            new_patient: None,
            doctor_id: None,
            nurse_staff_id: None,
            address: "House 9".into(),
            scheduled_at: "2026-12-17 11:00:00".into(),
            charge_paise: 0,
            notes: None,
        },
    )
    .unwrap_err();
    assert!(error.to_string().contains("Assign at least one of doctor or nurse"));
    std::fs::remove_file(path).ok();
}

#[test]
fn a_doctor_who_does_not_take_home_visits_is_refused() {
    let (path, events, patient_id) = setup();
    let doctor_id = doctor(&path, false);
    let error = schedule(
        &path,
        &events,
        &reception(),
        ScheduleHomeVisit {
            patient_id: Some(patient_id),
            new_patient: None,
            doctor_id: Some(doctor_id),
            nurse_staff_id: None,
            address: "House 9".into(),
            scheduled_at: "2026-12-17 11:00:00".into(),
            charge_paise: 100_000,
            notes: None,
        },
    )
    .unwrap_err();
    assert_eq!(error.code(), "HOME_VISIT_DISABLED");
    std::fs::remove_file(path).ok();
}

#[test]
fn a_non_desk_role_cannot_schedule_a_home_visit() {
    let (path, events, patient_id) = setup();
    let doctor_id = doctor(&path, true);
    let error = schedule(
        &path,
        &events,
        &SessionUser::test(Role::Doctor, Some(doctor_id)),
        ScheduleHomeVisit {
            patient_id: Some(patient_id),
            new_patient: None,
            doctor_id: Some(doctor_id),
            nurse_staff_id: None,
            address: "House 9".into(),
            scheduled_at: "2026-12-17 11:00:00".into(),
            charge_paise: 100_000,
            notes: None,
        },
    )
    .unwrap_err();
    assert_eq!(error.code(), "FORBIDDEN");
    std::fs::remove_file(path).ok();
}
