use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::NaiveDateTime;
use rusqlite::Connection;

use super::*;
use crate::models::shift::OpenShift;
use crate::models::role::RoleProfile;
use crate::models::shift::{CloseShift, PauseShift, ResumeShift};
use crate::services::lan_guard;

/// Older tests open shifts for usernames that have no account; a shift needs
/// an owner now, so test builds create one on the fly.
pub(super) fn ensure_user(connection: &Connection, username: &str) -> i64 {
    connection
        .execute(
            // Inactive, so notification fan-out in other tests skips it.
            "INSERT OR IGNORE INTO users (username, display_name, password_hash, role, active) \
             VALUES (?1, ?1, 'x', 'accountant', 0)",
            [username],
        )
        .expect("test user");
    shift_session_repo::user_id_for(connection, username)
        .expect("lookup")
        .expect("test user id")
}

fn test_db() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-shift-test-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    // These tests cover the OTP path, which is the one used while QR attendance is off.
    crate::db::repositories::settings_repo::set(&db::open(&path).expect("db"), "qr_attendance.enabled", "false").expect("qr off");
    path
}

fn user(path: &Path, username: &str, role: RoleProfile) -> SessionUser {
    let id = ensure_user(&db::open(path).expect("open"), username);
    SessionUser::test_as(id, username, username, role, None)
}

fn at(value: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M").expect("time")
}

fn open_as(path: &Path, username: &str, now: &str) -> Result<Shift, AppError> {
    open_at(
        path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-12-02".into(),
            opened_by: Some(username.into()),
            opening_cash_paise: 10_000,
        },
        at(now),
    )
}

fn sql(path: &Path, statement: &str) {
    db::open(path).expect("open").execute_batch(statement).expect("sql");
}

fn issue_otp(path: &Path, user_id: i64, code: &str) {
    db::open(path)
        .expect("open")
        .execute(
            "INSERT INTO shift_close_otps (user_id, otp_code, expires_at) \
             VALUES (?1, ?2, datetime('now', '+5 minutes'))",
            rusqlite::params![user_id, code],
        )
        .expect("otp");
}

fn close_input(shift_id: i64, otp: Option<&str>) -> CloseShift {
    CloseShift { shift_id, actual_cash_paise: 10_000, notes: None, otp_code: otp.map(Into::into), qr_code: None }
}

#[test]
fn late_minutes_come_from_the_roster_and_are_never_negative() {
    let path = test_db();
    let recep = user(&path, "recep", RoleProfile::Reception);
    sql(
        &path,
        &format!(
            "INSERT INTO staff (id, name, role, monthly_salary_paise) VALUES (7, 'Recep', 'receptionist', 0);
             UPDATE users SET staff_id = 7 WHERE id = {};
             INSERT INTO duty_rosters (staff_id, roster_date, shift_type, start_time)
             VALUES (7, '2026-12-02', 'morning', '09:00');",
            recep.id
        ),
    );
    let first = open_as(&path, "recep", "2026-12-02 09:15").expect("open");
    assert_eq!(first.late_minutes, 15);
    assert_eq!(first.scheduled_start_time.as_deref(), Some("09:00"));
    sql(&path, &format!("UPDATE shifts SET closed_at = datetime('now') WHERE id = {}", first.id));
    sql(&path, "UPDATE shift_sessions SET ended_at = datetime('now'), ended_reason = 'closed'");
    assert_eq!(open_as(&path, "recep", "2026-12-02 08:55").expect("second").late_minutes, 0);
    let other = open_as(&path, "nobody-rostered", "2026-12-02 11:00").expect("no roster");
    assert_eq!(other.late_minutes, 0);
    assert!(other.scheduled_start_time.is_none());
}

#[test]
fn pause_resume_and_close_sum_session_minutes() {
    // Pharmacy, not reception: reception's own shift close is exempt from
    // QR/OTP proof (Part A) — this test covers every other non-admin role.
    let path = test_db();
    let recep = user(&path, "pharm", RoleProfile::Pharmacy);
    let shift = open_as(&path, "pharm", "2026-12-02 09:00").expect("open");
    let conn = db::open(&path).expect("open");
    assert!(gate::require_active_session(&conn, recep.id).is_ok());

    let paused = pause_shift(
        &path,
        PauseShift { shift_id: shift.id, reason: "emergency".into(), notes: None },
        &recep,
    )
    .expect("pause");
    assert_eq!(paused.status, "paused");
    let gate = gate::require_active_session(&conn, recep.id).expect_err("paused blocks");
    assert_eq!(gate.code(), "SHIFT_PAUSED");
    let again = pause_shift(
        &path,
        PauseShift { shift_id: shift.id, reason: "break".into(), notes: None },
        &recep,
    );
    assert_eq!(again.expect_err("already paused").code(), "SHIFT_ALREADY_PAUSED");

    resume_shift(&path, ResumeShift { shift_id: shift.id }, &recep).expect("resume");
    // 09:00-10:00 worked, paused until 10:30, then 10:30-12:00.
    sql(
        &path,
        &format!(
            "UPDATE shift_sessions SET started_at = '2026-12-02 04:00:00', ended_at = '2026-12-02 05:00:00'
               WHERE shift_id = {0} AND ended_reason = 'paused';
             UPDATE shift_sessions SET started_at = '2026-12-02 05:30:00'
               WHERE shift_id = {0} AND ended_at IS NULL;",
            shift.id
        ),
    );
    let missing = close(&path, close_input(shift.id, None), &recep, lan_guard::loopback());
    assert_eq!(missing.expect_err("otp").code(), "OTP_REQUIRED");
    issue_otp(&path, recep.id, "123456");
    sql(&path, "UPDATE shift_sessions SET started_at = datetime('now', '-90 minutes') WHERE ended_at IS NULL");
    let closed = close(&path, close_input(shift.id, Some("123456")), &recep, lan_guard::loopback())
        .expect("close");
    assert_eq!(closed.status, "closed");
    assert_eq!(closed.close_reason.as_deref(), Some("closed"));
    assert!((149..=151).contains(&closed.total_worked_minutes), "{}", closed.total_worked_minutes);
    let view: i64 = conn
        .query_row(
            "SELECT total_minutes FROM v_user_working_hours WHERE user_id = ?1",
            [recep.id],
            |row| row.get(0),
        )
        .expect("view");
    assert_eq!(view, closed.total_worked_minutes);
    assert_eq!(gate::require_active_session(&conn, recep.id).expect_err("closed").code(), "NO_ACTIVE_SHIFT");

    // Same day, a second shift opens with no "already worked today" block.
    let second = open_as(&path, "recep", "2026-12-02 13:00").expect("second shift");
    assert!(second.id > shift.id);
}

#[test]
fn users_hold_independent_shifts_and_only_owner_or_admin_acts() {
    let path = test_db();
    let a = user(&path, "desk-a", RoleProfile::Reception);
    let b = user(&path, "desk-b", RoleProfile::Reception);
    let admin = user(&path, "admin", RoleProfile::Admin);
    let shift_a = open_as(&path, "desk-a", "2026-12-02 09:00").expect("a");
    let shift_b = open_as(&path, "desk-b", "2026-12-02 09:00").expect("b");
    assert_ne!(shift_a.id, shift_b.id);
    assert_eq!(open_as(&path, "desk-a", "2026-12-02 10:00").expect_err("one open").code(), "SHIFT_ALREADY_OPEN");

    let foreign = pause_shift(&path, PauseShift { shift_id: shift_a.id, reason: "break".into(), notes: None }, &b);
    assert_eq!(foreign.expect_err("not owner").code(), "FORBIDDEN");
    issue_otp(&path, b.id, "654321");
    let foreign_close = close(&path, close_input(shift_a.id, Some("654321")), &b, lan_guard::loopback());
    assert_eq!(foreign_close.expect_err("not owner").code(), "FORBIDDEN");
    let other = PauseShift { shift_id: shift_a.id, reason: "other".into(), notes: None };
    assert!(matches!(pause_shift(&path, other, &a), Err(AppError::Validation(_))));

    let forced = pause_shift(&path, PauseShift { shift_id: shift_a.id, reason: "emergency".into(), notes: None }, &admin)
        .expect("force pause");
    assert_eq!(forced.paused_by.as_deref(), Some("admin"));
    resume_shift(&path, ResumeShift { shift_id: shift_a.id }, &admin).expect("force resume");
    let closed = close(&path, close_input(shift_a.id, None), &admin, lan_guard::loopback()).expect("force close");
    assert_eq!(closed.close_reason.as_deref(), Some("forced"));
    let audits: i64 = db::open(&path)
        .expect("open")
        .query_row(
            "SELECT COUNT(*) FROM audit_log WHERE actor = 'admin' AND event_type IN \
             ('shift.force_pause', 'shift.force_resume', 'shift.force_close')",
            [],
            |row| row.get(0),
        )
        .expect("audit");
    assert_eq!(audits, 3);
    let conn = db::open(&path).expect("open");
    assert!(gate::require_active_session(&conn, b.id).is_ok());
}

#[test]
fn stale_shifts_are_auto_closed_without_otp() {
    let path = test_db();
    let recep = user(&path, "recep", RoleProfile::Reception);
    let stale = open_as(&path, "recep", "2026-12-02 09:00").expect("open");
    sql(&path, &format!("UPDATE shifts SET opened_at = datetime('now', '-13 hours') WHERE id = {}", stale.id));
    let fresh = open_as(&path, "other", "2026-12-02 09:00").expect("fresh");
    assert_eq!(auto_close_stale_shifts(&path).expect("sweep"), vec![stale.id]);
    let conn = db::open(&path).expect("open");
    let closed = shift_repo::find_by_id(&conn, stale.id).expect("find").expect("shift");
    assert_eq!(closed.status, "abandoned");
    assert_eq!(closed.close_reason.as_deref(), Some("auto"));
    assert!(shift_repo::find_by_id(&conn, fresh.id).expect("find").expect("shift").closed_at.is_none());
    assert_eq!(gate::require_active_session(&conn, recep.id).expect_err("closed").code(), "NO_ACTIVE_SHIFT");
}
