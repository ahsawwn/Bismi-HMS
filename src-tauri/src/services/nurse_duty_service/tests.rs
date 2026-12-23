use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::user::Role;
use crate::services::attendance_service;

fn setup() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-nurse-duty-test-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO wards (id, name, ward_type) VALUES (1, 'General', 'general');
             INSERT INTO staff (id, name, role, assigned_ward_id) VALUES (1, 'Nurse Sana', 'nurse', 1);
             INSERT INTO users (id, username, display_name, password_hash, role, staff_id) VALUES
               (1, 'sana', 'Nurse Sana', 'x', 'nurse', 1);
             INSERT INTO doctors (id, name, home_visit_enabled) VALUES (1, 'Dr Ayesha', 1), (99, 'Dr Other', 0);
             INSERT INTO users (id, username, display_name, password_hash, role, doctor_id) VALUES
               (2, 'ayesha', 'Dr Ayesha', 'x', 'doctor', 1),
               (3, 'other', 'Dr Other', 'x', 'doctor', 99);
             INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '2026-12-13');
             INSERT INTO visits (id, shift_id, patient_name, doctor_id, visit_type, home_visit_nurse_id)
               VALUES (1, 1, 'Home Visit Patient', 1, 'home_visit', 1);",
        )
        .expect("seed");
    path
}

fn sana() -> SessionUser {
    let mut user = SessionUser::test_as(1, "sana", "Nurse Sana", Role::Nurse, None);
    user.staff_id = Some(1);
    user
}

fn dr_ayesha() -> SessionUser {
    SessionUser::test_as(2, "ayesha", "Dr Ayesha", Role::Doctor, Some(1))
}

fn other_doctor() -> SessionUser {
    SessionUser::test_as(3, "other", "Dr Other", Role::Doctor, Some(99))
}

/// The assigned doctor may also start/complete the same home visit the nurse
/// is assigned to — whichever of the two actually went.
#[test]
fn the_assigned_doctor_can_start_and_complete_a_home_visit() {
    let path = setup();
    start_home_visit(&path, &dr_ayesha(), 1).expect("doctor starts");
    let detail = get_home_visit(&path, &dr_ayesha(), 1).expect("doctor reads");
    assert!(detail.started_at.is_some());
    complete_home_visit(&path, &dr_ayesha(), 1).expect("doctor completes");
    let detail = get_home_visit(&path, &sana(), 1).expect("nurse reads");
    assert!(detail.ended_at.is_some());
    assert!(detail.duration_minutes.is_some());
    std::fs::remove_file(path).ok();
}

/// A doctor who is not assigned to this home visit is refused.
#[test]
fn an_unassigned_doctor_cannot_touch_the_home_visit() {
    let path = setup();
    let error = start_home_visit(&path, &other_doctor(), 1).unwrap_err();
    assert_eq!(error.code(), "FORBIDDEN");
    std::fs::remove_file(path).ok();
}

/// Loopback stands in for "at the attendance station" so check-in does not
/// need a QR token — the duty sync under test runs the same way either path.
fn ip() -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))
}

fn status(path: &std::path::Path, user_id: i64) -> String {
    db::open(path)
        .expect("open")
        .query_row("SELECT nurse_duty_status FROM users WHERE id = ?1", [user_id], |row| row.get(0))
        .expect("status")
}

/// 1–2: check-in sets duty on; pause (with a reason) sets it paused.
#[test]
fn check_in_sets_on_duty_then_pause_sets_paused() {
    let path = setup();
    attendance_service::check_in(&path, &sana(), ip()).expect("check in");
    assert_eq!(status(&path, 1), "on");

    let paused = set_my_duty_status(&path, &sana(), "paused", Some("Prayer break".into())).expect("pause");
    assert_eq!(paused.status, "paused");
    assert_eq!(status(&path, 1), "paused");
    assert_eq!(paused.reason.as_deref(), Some("Prayer break"));
    std::fs::remove_file(path).ok();
}

/// 3: reception's picker is empty while the nurse is paused.
#[test]
fn paused_nurse_is_hidden_from_the_on_duty_picker() {
    let path = setup();
    attendance_service::check_in(&path, &sana(), ip()).expect("check in");
    assert_eq!(list_on_duty_nurses(&path).expect("list").len(), 1);

    set_my_duty_status(&path, &sana(), "paused", Some("Leaving premises".into())).expect("pause");
    assert!(list_on_duty_nurses(&path).expect("list").is_empty());
    std::fs::remove_file(path).ok();
}

/// 4–5: starting the home visit shows "on" even while paused; completing it
/// reverts to the paused state underneath.
#[test]
fn home_visit_overrides_a_paused_status_until_it_completes() {
    let path = setup();
    attendance_service::check_in(&path, &sana(), ip()).expect("check in");
    set_my_duty_status(&path, &sana(), "paused", Some("Leaving premises".into())).expect("pause");
    assert_eq!(status(&path, 1), "paused");

    let during = start_home_visit(&path, &sana(), 1).expect("start");
    assert_eq!(during.status, "on");
    assert!(during.on_home_visit);
    // The stored column is untouched — only the effective view changed.
    assert_eq!(status(&path, 1), "paused");

    let after = complete_home_visit(&path, &sana(), 1).expect("complete");
    assert_eq!(after.status, "paused");
    assert!(!after.on_home_visit);
    std::fs::remove_file(path).ok();
}

/// 6: resume duty flips paused back to on.
#[test]
fn resume_duty_sets_on() {
    let path = setup();
    attendance_service::check_in(&path, &sana(), ip()).expect("check in");
    set_my_duty_status(&path, &sana(), "paused", Some("Meal break".into())).expect("pause");
    let resumed = set_my_duty_status(&path, &sana(), "on", None).expect("resume");
    assert_eq!(resumed.status, "on");
    assert_eq!(status(&path, 1), "on");
    std::fs::remove_file(path).ok();
}

#[test]
fn cannot_pause_or_resume_before_checking_in() {
    let path = setup();
    let error = set_my_duty_status(&path, &sana(), "paused", None).unwrap_err();
    assert_eq!(error.code(), "NOT_CHECKED_IN");
    std::fs::remove_file(path).ok();
}

/// `record_event("check_out", ...)` is the single choke point every
/// checkout path (manual, OTP, QR) runs through — exercised directly here
/// rather than via the full OTP flow, which is not this feature's concern.
#[test]
fn check_out_event_sets_off() {
    let path = setup();
    attendance_service::check_in(&path, &sana(), ip()).expect("check in");
    assert_eq!(status(&path, 1), "on");
    let connection = db::open(&path).expect("open");
    attendance_service::record_event(&connection, 1, "check_out", "manual", None, None, None)
        .expect("event");
    assert_eq!(status(&path, 1), "off");
    std::fs::remove_file(path).ok();
}
