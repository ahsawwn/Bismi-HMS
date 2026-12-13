//! The stuck-shift fix: sign-out pauses, the gate and `open_shift` share one
//! state predicate, and paused/orphaned shifts are resumed or closed.

use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;

use super::*;
use crate::models::role::RoleProfile;
use crate::models::shift::{CloseOrphanedShift, OpenShift};
use crate::services::{events::EventBus, session_service};

const IP: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

fn test_db() -> PathBuf {
    let path = std::env::temp_dir().join(format!("bismi-recovery-{}.db", uuid::Uuid::new_v4()));
    db::run_migrations(&path).expect("migrations");
    // These tests cover the OTP path, which is the one used while QR attendance is off.
    crate::db::repositories::settings_repo::set(&db::open(&path).expect("db"), "qr_attendance.enabled", "false").expect("qr off");
    path
}

fn person(path: &Path, username: &str, role: RoleProfile, db_role: &str) -> SessionUser {
    let connection = db::open(path).expect("open");
    let id = tests::ensure_user(&connection, username);
    connection
        .execute("UPDATE users SET role = ?2, active = 1 WHERE id = ?1", rusqlite::params![id, db_role])
        .expect("role");
    SessionUser::test_as(id, username, username, role, None)
}

fn open_for(path: &Path, username: &str) -> Result<Shift, AppError> {
    open(
        path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: chrono::Local::now().format("%Y-%m-%d").to_string(),
            opened_by: Some(username.into()),
            opening_cash_paise: 0,
        },
    )
}

fn sign_in(path: &Path, user: &SessionUser) -> String {
    session_service::issue(path, user, IP).expect("login").token
}

fn sign_out(path: &Path, user: &SessionUser, token: &str) {
    session_service::revoke_token(path, token).expect("revoke");
    pause_after_logout(path, user);
}

fn state(path: &Path, user: &SessionUser) -> String {
    context_for(path, user).expect("context").expect("shift").state
}

fn otp(path: &Path, user_id: i64, code: &str) {
    db::open(path)
        .expect("open")
        .execute(
            "INSERT INTO shift_close_otps (user_id, otp_code, expires_at) \
             VALUES (?1, ?2, datetime('now', '+5 minutes'))",
            rusqlite::params![user_id, code],
        )
        .expect("otp");
}

fn close_input(shift_id: i64, cash: Option<i64>, otp: Option<&str>, admin_override: bool) -> CloseOrphanedShift {
    CloseOrphanedShift {
        shift_id,
        closing_cash_paise: cash,
        otp_code: otp.map(Into::into),
        qr_code: None,
        admin_override,
        notes: Some("Left without closing".into()),
    }
}

#[test]
fn logout_pauses_and_the_next_login_sees_paused_not_open() {
    let path = test_db();
    let events = EventBus::new();
    let recep = person(&path, "recep", RoleProfile::Reception, "reception");
    let token = sign_in(&path, &recep);
    let shift = open_for(&path, "recep").expect("open");
    assert_eq!(state(&path, &recep), "active");

    sign_out(&path, &recep, &token);
    let _token = sign_in(&path, &recep);
    let context = context_for(&path, &recep).expect("context").expect("still open");
    assert_eq!((context.id, context.state.as_str()), (shift.id, "paused"));
    assert_eq!(context.pause_reason.as_deref(), Some("logged_out"));

    // The old bug: the gate offered "Open a shift" and the server refused it.
    // Now the refusal names the shift and its state so the client recovers.
    let refused = open_for(&path, "recep").expect_err("one open shift per user");
    assert_eq!(refused.code(), "SHIFT_ALREADY_OPEN");
    let data = refused.data().expect("structured data");
    assert_eq!(data["existing_shift_id"], shift.id);
    assert_eq!(data["state"], "paused");
    assert_eq!(data["can_resume"], true);

    resume_orphaned_shift(&path, &events, shift.id, &recep).expect("resume");
    assert_eq!(state(&path, &recep), "active");
}

#[test]
fn a_phone_sign_out_does_not_pause_the_desk() {
    let path = test_db();
    let recep = person(&path, "recep", RoleProfile::Reception, "reception");
    let _desk = sign_in(&path, &recep);
    let phone = sign_in(&path, &recep);
    open_for(&path, "recep").expect("open");
    sign_out(&path, &recep, &phone);
    assert_eq!(state(&path, &recep), "active");
}

#[test]
fn expired_sessions_are_paused_by_the_sweep_never_closed() {
    let path = test_db();
    let recep = person(&path, "recep", RoleProfile::Reception, "reception");
    let token = sign_in(&path, &recep);
    let shift = open_for(&path, "recep").expect("open");
    db::open(&path)
        .expect("open")
        .execute("UPDATE sessions SET expires_at = '2000-01-01 00:00:00' WHERE token = ?1", [&token])
        .expect("expire");
    assert_eq!(pause_signed_out_shifts(&path).expect("sweep"), vec![shift.id]);
    let context = context_for(&path, &recep).expect("context").expect("still open");
    assert_eq!((context.state.as_str(), context.pause_reason.as_deref()), ("paused", Some("session_expired")));
    assert!(pause_signed_out_shifts(&path).expect("sweep").is_empty(), "paused once");
}

#[test]
fn orphaned_shift_is_reported_resumed_and_closed_with_otp() {
    // Pharmacy, not reception: reception's own shift close (including from
    // recovery) is exempt from QR/OTP proof (Part A) — this test covers
    // every other non-admin role.
    let path = test_db();
    let events = EventBus::new();
    let recep = person(&path, "pharm", RoleProfile::Pharmacy, "pharmacy");
    let shift = open_for(&path, "pharm").expect("open");
    // Integrity hole: open, not paused, no running session.
    db::open(&path)
        .expect("open")
        .execute("UPDATE shift_sessions SET ended_at = datetime('now'), ended_reason = 'crashed'", [])
        .expect("orphan");
    assert_eq!(state(&path, &recep), "orphaned");
    let refused = open_for(&path, "pharm").expect_err("blocked");
    assert_eq!(refused.data().expect("data")["state"], "orphaned");

    resume_orphaned_shift(&path, &events, shift.id, &recep).expect("resume");
    assert_eq!(state(&path, &recep), "active");
    let twice = resume_orphaned_shift(&path, &events, shift.id, &recep).expect_err("running");
    assert_eq!(twice.code(), "SHIFT_ACTIVE");

    // Orphan it again and close it: a non-admin needs the cash count and an OTP.
    pause_shift(&path, crate::models::shift::PauseShift { shift_id: shift.id, reason: "break".into(), notes: None }, &recep)
        .expect("pause");
    let no_cash = close_orphaned_shift(&path, &events, close_input(shift.id, None, None, true), &recep, IP);
    assert_eq!(no_cash.expect_err("admin only").code(), "VALIDATION_ERROR");
    let no_otp = close_orphaned_shift(&path, &events, close_input(shift.id, Some(0), None, false), &recep, IP);
    assert_eq!(no_otp.expect_err("otp").code(), "OTP_REQUIRED");
    otp(&path, recep.id, "246810");
    let closed = close_orphaned_shift(&path, &events, close_input(shift.id, Some(0), Some("246810"), false), &recep, IP)
        .expect("close");
    assert!(closed.closed_at.is_some());
    assert!(context_for(&path, &recep).expect("context").is_none(), "a new shift can be opened");
    open_for(&path, "pharm").expect("new shift");

    let audit: i64 = db::open(&path)
        .expect("open")
        .query_row("SELECT COUNT(*) FROM audit_log WHERE event_type = 'shift.recovered'", [], |r| r.get(0))
        .expect("audit");
    assert_eq!(audit, 2);
}

#[test]
fn admin_closes_an_orphaned_shift_without_cash_and_admins_hear_of_recovery() {
    let path = test_db();
    let events = EventBus::new();
    let admin = person(&path, "boss", RoleProfile::Admin, "admin");
    let other_admin = person(&path, "boss2", RoleProfile::Admin, "admin");
    let recep = person(&path, "recep", RoleProfile::Reception, "reception");
    let shift = open_for(&path, "recep").expect("open");
    db::open(&path)
        .expect("open")
        .execute("UPDATE shift_sessions SET ended_at = datetime('now'), ended_reason = 'crashed'", [])
        .expect("orphan");

    let stranger = person(&path, "recep2", RoleProfile::Reception, "reception");
    let forbidden = resume_orphaned_shift(&path, &events, shift.id, &stranger).expect_err("not theirs");
    assert_eq!(forbidden.code(), "FORBIDDEN");

    let closed = close_orphaned_shift(&path, &events, close_input(shift.id, None, None, true), &admin, IP)
        .expect("admin force close");
    assert_eq!(closed.close_reason.as_deref(), Some("forced"));
    assert!(context_for(&path, &recep).expect("context").is_none());

    let told: Vec<i64> = {
        let connection = db::open(&path).expect("open");
        let mut statement = connection
            .prepare("SELECT user_id FROM notification_queue WHERE kind = 'shift_recovered'")
            .expect("q");
        statement.query_map([], |r| r.get(0)).expect("rows").collect::<Result<_, _>>().expect("ids")
    };
    assert_eq!(told, vec![other_admin.id], "every other active admin, never the actor");
}
