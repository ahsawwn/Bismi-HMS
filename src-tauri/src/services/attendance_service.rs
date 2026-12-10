//! Staff attendance pairs (`attendance`) and the append-only timeline
//! (`attendance_events`) worked time is computed from. While QR attendance is
//! on, check-in, check-out, pause and shift close go through
//! `qr_attendance_service` (the reception PC's code proves presence); the
//! plain commands here stay for QR-off installs, the attendance station host
//! itself and the OTP fallback.

use std::net::IpAddr;
use std::path::Path;

use chrono::Local;
use rusqlite::Connection;

use crate::db::{self, repositories::attendance_event_repo, repositories::attendance_repo, repositories::shift_repo, repositories::shift_session_repo};
use crate::errors::AppError;
use crate::models::attendance::Attendance;
use crate::models::shift::Shift;
use crate::models::user::SessionUser;
use crate::services::{lan_guard, otp_service, qr_attendance_service as qr};

mod board;
mod worked;
pub use board::{list_for_date_range, roster};
pub use worked::worked_today_in;

#[cfg(test)]
mod tests;

pub fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}


/// Only one open attendance at a time; after checking out, staff on a split
/// shift may check in again the same day.
/// Without a code this works only while QR attendance is off, for an admin,
/// or on the attendance station host itself (loopback: it is at reception).
pub fn check_in(db_path: &Path, user: &SessionUser, ip: IpAddr) -> Result<Attendance, AppError> {
    let mut connection = db::open(db_path)?;
    let settings = qr::settings_in(&connection)?;
    let at_station = ip.is_loopback() || ip == lan_guard::loopback();
    if settings.enabled && user.role != crate::models::role::RoleProfile::Admin && !at_station {
        return Err(qr::required());
    }
    let transaction = connection.transaction()?;
    let attendance = check_in_in(&transaction, user.id, ip, "manual", None)?;
    transaction.commit()?;
    Ok(attendance)
}

/// Opens the attendance pair and writes the `check_in` event.
/// Also auto-creates/links a shift session for the user if one doesn't exist today.
pub fn check_in_in(
    connection: &Connection,
    user_id: i64,
    ip: IpAddr,
    method: &str,
    qr_token_id: Option<i64>,
) -> Result<Attendance, AppError> {
    if attendance_repo::find_open(connection, user_id)?.is_some() {
        return Err(AppError::Domain {
            code: "ALREADY_CHECKED_IN",
            message: "You are already checked in.".into(),
        });
    }
    let attendance = attendance_repo::check_in(connection, user_id, &today(), &ip.to_string())?;

    // Auto-create shift if not already created for today
    let shift_option = shift_repo::open_for_user(&connection, user_id)?;
    let shift = match shift_option {
        Some(s) => s,
        None => {
            // Create a new auto-shift for today
            let now = chrono::Local::now();
            Shift { id: 0, shift_type: "auto".into(), business_date: today(), opened_at: now.format("%Y-%m-%d %H:%M:%S").to_string(), opened_by: Some(user_id.to_string()), opening_cash_paise: 0, closed_at: None, closed_by: None, closing_cash_expected_paise: None, closing_cash_actual_paise: None, notes: None, user_id: Some(user_id), status: "active".into(), paused_at: None, pause_reason: None, paused_by: None, scheduled_start_time: None, late_minutes: 0, total_worked_minutes: 0, close_reason: None }
        }
    };
    let session = shift_session_repo::start(&connection, shift.id, user_id, None)?;

    // Link attendance to the shift session
    attendance_repo::link_attendance_to_shift_session(connection, attendance.id, session.id)?;

    record_event(connection, user_id, "check_in", method, qr_token_id, Some(shift.id), None)?;
    Ok(attendance)
}

/// One `attendance_events` row; `note` goes into the JSON metadata.
pub fn record_event(
    connection: &Connection,
    user_id: i64,
    event_type: &str,
    method: &str,
    qr_token_id: Option<i64>,
    shift_id: Option<i64>,
    note: Option<&str>,
) -> Result<i64, AppError> {
    let metadata = note.map(|note| serde_json::json!({ "notes": note }).to_string());
    attendance_event_repo::insert(
        connection,
        &attendance_event_repo::NewEvent { user_id, event_type, method, qr_token_id, shift_id, metadata },
    )
}

pub fn check_out(
    db_path: &Path,
    user: &SessionUser,
    otp_code: &str,
    ip: IpAddr,
) -> Result<Attendance, AppError> {
    let result = check_out_inner(db_path, user.id, otp_code, ip);
    otp_service::after_attempt(db_path, user.id, result)
}

fn check_out_inner(
    db_path: &Path,
    user_id: i64,
    otp_code: &str,
    ip: IpAddr,
) -> Result<Attendance, AppError> {
    let mut connection = db::open(db_path)?;
    qr::ensure_otp_allowed(&qr::settings_in(&connection)?)?;
    let transaction = connection.transaction()?;
    let open = require_open(&transaction, user_id)?;
    let otp_id = otp_service::consume_in(&transaction, user_id, otp_code)?;
    let attendance = attendance_repo::check_out(&transaction, open.id, &ip.to_string(), Some(otp_id))?;
    record_event(&transaction, user_id, "check_out", "otp", None, None, None)?;
    transaction.commit()?;
    Ok(attendance)
}

pub fn require_open(connection: &Connection, user_id: i64) -> Result<Attendance, AppError> {
    attendance_repo::find_open(connection, user_id)?.ok_or_else(|| AppError::Domain {
        code: "NOT_CHECKED_IN",
        message: "You are not checked in.".into(),
    })
}

/// Closes the open pair (no event: the caller writes `check_out` or
/// `shift_close`). Shift close uses it with the OTP that authorised it, if
/// any. Not being checked in is not an error there.
pub fn check_out_in(
    connection: &Connection,
    user_id: i64,
    ip: IpAddr,
    otp_id: Option<i64>,
) -> Result<Option<Attendance>, AppError> {
    match attendance_repo::find_open(connection, user_id)? {
        Some(open) => Ok(Some(attendance_repo::check_out(
            connection,
            open.id,
            &ip.to_string(),
            otp_id,
        )?)),
        None => Ok(None),
    }
}

/// "Am I checked in?": the open record (even from yesterday's night shift),
/// else today's latest closed one, else nothing.
pub fn get_today(db_path: &Path, user_id: i64) -> Result<Option<Attendance>, AppError> {
    let connection = db::open(db_path)?;
    if let Some(open) = attendance_repo::find_open(&connection, user_id)? {
        return Ok(Some(open));
    }
    attendance_repo::find_latest_on(&connection, user_id, &today())
}
