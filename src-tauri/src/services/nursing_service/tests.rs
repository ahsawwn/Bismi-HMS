use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::user::Role;

fn setup() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-nursing-test-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO wards (id, name, ward_type) VALUES (1, 'General', 'general'), (2, 'ICU', 'icu');
             INSERT INTO beds (id, ward_id, bed_number, status) VALUES
               (1, 1, 'G-1', 'occupied'), (2, 1, 'G-2', 'available'), (3, 2, 'I-1', 'occupied');
             INSERT INTO patients (id, name, allergies) VALUES (1, 'Ward Patient', 'Penicillin'), (2, 'ICU Patient', NULL);
             INSERT INTO doctors (id, name) VALUES (1, 'Dr Ayesha');
             INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '2026-12-01');
             INSERT INTO visits (id, shift_id, patient_name, patient_id, doctor_id) VALUES (1, 1, 'Ward Patient', 1, 1);
             INSERT INTO admissions (id, patient_id, bed_id, doctor_id, visit_id, daily_rate_paise) VALUES
               (1, 1, 1, 1, 1, 5000), (2, 2, 3, NULL, NULL, 9000);
             INSERT INTO staff (id, name, role, assigned_ward_id) VALUES (1, 'Nurse Sana', 'nurse', 1), (2, 'Nurse NoWard', 'nurse', NULL);
             INSERT INTO users (id, username, display_name, password_hash, role, staff_id, doctor_id) VALUES
               (1, 'admin', 'Admin', 'x', 'admin', NULL, NULL),
               (2, 'sana', 'Nurse Sana', 'x', 'nurse', 1, NULL),
               (3, 'doc', 'Dr Ayesha', 'x', 'doctor', NULL, 1);
             INSERT INTO iv_recordings (id, visit_id, doctor_id, medicine_name, dosage, created_by)
               VALUES (1, 1, 1, 'Normal saline 1000 ml', '100 ml/h', 'doc');",
        )
        .expect("seed");
    path
}

fn nurse(staff_id: Option<i64>) -> SessionUser {
    let mut user = SessionUser::test_as(2, "sana", "Nurse Sana", Role::Nurse, None);
    user.staff_id = staff_id;
    user
}

fn code(error: AppError) -> String {
    error.code().to_owned()
}

fn reading() -> VitalsInput {
    VitalsInput { temperature_c: Some(38.5), pulse_bpm: Some(115), ..VitalsInput::default() }
}

#[test]
fn nurse_is_scoped_to_the_assigned_ward() {
    let path = setup();
    let sana = nurse(Some(1));
    let wards = list_wards(&path, &sana).expect("wards");
    assert_eq!(wards.iter().map(|ward| ward.id).collect::<Vec<_>>(), vec![1]);
    assert_eq!(list_wards(&path, &SessionUser::test(Role::Admin, None)).expect("all").len(), 2);

    let beds = list_ward_beds(&path, &sana, 1).expect("beds");
    assert_eq!(beds.len(), 2);
    assert_eq!(beds[0].admission_id, Some(1));
    assert_eq!(list_ward_admissions(&path, &sana, 1).expect("admissions").len(), 1);

    assert_eq!(code(list_ward_beds(&path, &sana, 2).unwrap_err()), "FORBIDDEN");
    assert_eq!(code(get_admission_detail(&path, &sana, 2).unwrap_err()), "FORBIDDEN");
    assert_eq!(code(record_vitals(&path, &sana, 2, reading()).unwrap_err()), "FORBIDDEN");
    assert_eq!(code(list_wards(&path, &nurse(Some(2))).unwrap_err()), "NO_WARD_ASSIGNED");
    assert_eq!(code(list_wards(&path, &nurse(None)).unwrap_err()), "NO_WARD_ASSIGNED");

    let detail = get_admission_detail(&path, &sana, 1).expect("detail");
    assert_eq!(detail.allergies.as_deref(), Some("Penicillin"));
    assert_eq!(detail.doctor_user_id, Some(3));
    std::fs::remove_file(path).ok();
}

#[test]
fn vitals_are_validated_and_follow_the_stay_across_a_transfer() {
    let path = setup();
    let sana = nurse(Some(1));
    assert_eq!(
        code(record_vitals(&path, &sana, 1, VitalsInput::default()).unwrap_err()),
        "VITALS_REQUIRED"
    );
    let bad = VitalsInput { bp_systolic: Some(80), bp_diastolic: Some(90), ..VitalsInput::default() };
    assert!(record_vitals(&path, &sana, 1, bad).is_err());
    let saved = record_vitals(&path, &sana, 1, reading()).expect("vitals");
    assert_eq!(saved.pulse_bpm, Some(115));
    assert_eq!(saved.recorded_by_name, "Nurse Sana");
    assert!(list_ward_admissions(&path, &sana, 1).expect("list")[0].last_vitals_at.is_some());

    // Transfer G-1 → G-2: a new admission row; the history follows it.
    db::open(&path)
        .expect("open")
        .execute_batch(
            "UPDATE admissions SET status = 'transferred', discharged_on = datetime('now') WHERE id = 1;
             INSERT INTO admissions (id, patient_id, bed_id, doctor_id, visit_id) VALUES (3, 1, 2, 1, 1);",
        )
        .expect("transfer");
    assert_eq!(list_vitals(&path, &sana, 3, None).expect("history").len(), 1);
    assert_eq!(code(record_vitals(&path, &sana, 1, reading()).unwrap_err()), "ADMISSION_NOT_ACTIVE");
    std::fs::remove_file(path).ok();
}

#[test]
fn notes_are_append_only() {
    let path = setup();
    let sana = nurse(Some(1));
    let note = add_admission_note(&path, &sana, 1, "  Patient comfortable  ").expect("note");
    assert_eq!(note.note, "Patient comfortable");
    let doctor = SessionUser::test_as(3, "doc", "Dr Ayesha", Role::Doctor, Some(1));
    add_admission_note(&path, &doctor, 1, "Continue fluids").expect("doctor note");
    assert_eq!(list_admission_notes(&path, &sana, 1).expect("notes").len(), 2);
    assert!(add_admission_note(&path, &sana, 1, "   ").is_err());
    let connection = db::open(&path).expect("open");
    assert!(connection.execute("UPDATE admission_notes SET note = 'x'", []).is_err());
    assert!(connection.execute("DELETE FROM admission_notes", []).is_err());
    std::fs::remove_file(path).ok();
}

#[test]
fn iv_status_only_moves_forward() {
    let path = setup();
    let sana = nurse(Some(1));
    let orders = admission_orders(&path, &sana, 1).expect("orders");
    assert_eq!(orders.iv_orders.len(), 1);
    assert_eq!(orders.iv_orders[0].status, "ordered");
    assert_eq!(code(update_iv_status(&path, &sana, 1, "completed").unwrap_err()), "IV_STATUS_INVALID");
    assert!(update_iv_status(&path, &sana, 1, "cancelled").is_err());
    let running = update_iv_status(&path, &sana, 1, "running").expect("running");
    assert_eq!(running.status, "running");
    assert_eq!(running.status_updated_by.as_deref(), Some("sana"));
    assert_eq!(update_iv_status(&path, &sana, 1, "completed").expect("done").status, "completed");
    let other_ward = nurse(Some(1));
    db::open(&path)
        .expect("open")
        .execute("UPDATE staff SET assigned_ward_id = 2 WHERE id = 1", [])
        .expect("move nurse");
    assert_eq!(code(update_iv_status(&path, &other_ward, 1, "running").unwrap_err()), "FORBIDDEN");
    std::fs::remove_file(path).ok();
}

#[test]
fn iv_pause_resume_notes_and_ward_listing() {
    let path = setup();
    let sana = nurse(Some(1));
    // Pausing an order still ordered (not yet running) is refused.
    assert_eq!(code(pause_iv(&path, &sana, 1, None).unwrap_err()), "IV_STATUS_INVALID");
    update_iv_status(&path, &sana, 1, "running").expect("running");

    let ward_orders = list_ward_iv_orders(&path, &sana, 1).expect("ward list");
    assert_eq!(ward_orders.len(), 1);
    assert_eq!(ward_orders[0].bed_label, "G-1");
    assert_eq!(ward_orders[0].order.status, "running");

    let paused = pause_iv(&path, &sana, 1, Some("Line blocked".into())).expect("pause");
    assert!(paused.paused_at.is_some());
    assert_eq!(paused.pause_reason.as_deref(), Some("Line blocked"));
    assert_eq!(paused.status, "running", "pause never changes status");
    assert_eq!(code(pause_iv(&path, &sana, 1, None).unwrap_err()), "IV_STATUS_INVALID");

    let resumed = resume_iv(&path, &sana, 1).expect("resume");
    assert!(resumed.paused_at.is_none());
    assert_eq!(code(resume_iv(&path, &sana, 1).unwrap_err()), "IV_STATUS_INVALID");

    let note = add_iv_note(&path, &sana, 1, "  Flow restarted  ").expect("note");
    assert_eq!(note.note, "Flow restarted");
    assert_eq!(list_iv_notes(&path, &sana, 1).expect("notes").len(), 1);
    let connection = db::open(&path).expect("open");
    assert!(connection.execute("UPDATE iv_notes SET note = 'x'", []).is_err());
    assert!(connection.execute("DELETE FROM iv_notes", []).is_err());

    update_iv_status(&path, &sana, 1, "completed").expect("complete");
    assert_eq!(list_ward_iv_orders(&path, &sana, 1).expect("ward list").len(), 0, "completed drops off the ward list");
    std::fs::remove_file(path).ok();
}

#[test]
fn nurse_accounts_need_a_ward() {
    use crate::models::user::CreateUser;
    use crate::services::user_service;
    let path = setup();
    let input = |staff_id: Option<i64>| CreateUser {
        username: format!("nurse{}", staff_id.unwrap_or(0)),
        full_name: "Nurse".into(),
        password: "Password123!".into(),
        role_code: "nurse".into(),
        staff_id,
        doctor_id: None,
    };
    assert_eq!(code(user_service::create(&path, 1, input(None)).unwrap_err()), "STAFF_LINK_REQUIRED");
    assert_eq!(
        code(user_service::create(&path, 1, input(Some(2))).unwrap_err()),
        "WARD_ASSIGNMENT_REQUIRED"
    );
    user_service::create(&path, 1, input(Some(1))).expect("nurse with ward");
    std::fs::remove_file(path).ok();
}
