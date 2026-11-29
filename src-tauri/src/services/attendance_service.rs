//! Staff attendance. Check-in is free; check-out (and a non-admin shift close,
//! which checks the closer out) needs a reception-issued OTP.

use std::net::IpAddr;
use std::path::Path;

use chrono::{Local, NaiveDate};
use rusqlite::Connection;

use crate::db::{self, repositories::attendance_repo, repositories::user_repo};
use crate::errors::AppError;
use crate::models::attendance::{Attendance, AttendanceRange, AttendanceRecord, AttendanceRosterRow};
use crate::models::user::SessionUser;
use crate::services::otp_service;

#[cfg(test)]
mod tests;

const MAX_RANGE_DAYS: i64 = 366;

pub fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn parse_date(value: &str, field: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::Validation(format!("{field} must be a YYYY-MM-DD date")))
}

/// Only one open attendance at a time; after checking out, staff on a split
/// shift may check in again the same day.
pub fn check_in(db_path: &Path, user: &SessionUser, ip: IpAddr) -> Result<Attendance, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    if attendance_repo::find_open(&transaction, user.id)?.is_some() {
        return Err(AppError::Domain {
            code: "ALREADY_CHECKED_IN",
            message: "You are already checked in.".into(),
        });
    }
    let attendance = attendance_repo::check_in(&transaction, user.id, &today(), &ip.to_string())?;
    transaction.commit()?;
    Ok(attendance)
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
    let transaction = connection.transaction()?;
    let open =
        attendance_repo::find_open(&transaction, user_id)?.ok_or_else(|| AppError::Domain {
            code: "NOT_CHECKED_IN",
            message: "You are not checked in.".into(),
        })?;
    let otp_id = otp_service::consume_in(&transaction, user_id, otp_code)?;
    let attendance = attendance_repo::check_out(&transaction, open.id, &ip.to_string(), otp_id)?;
    transaction.commit()?;
    Ok(attendance)
}

/// Used by shift close: checks the closer out (if they are in) with the OTP
/// that authorised the close. Not being checked in is not an error there.
pub fn check_out_in(
    connection: &Connection,
    user_id: i64,
    ip: IpAddr,
    otp_id: i64,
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

pub fn list_for_date_range(
    db_path: &Path,
    range: AttendanceRange,
) -> Result<Vec<AttendanceRecord>, AppError> {
    let from = parse_date(&range.from, "from")?;
    let to = parse_date(&range.to, "to")?;
    if to < from {
        return Err(AppError::Validation("to must not be before from".into()));
    }
    if (to - from).num_days() > MAX_RANGE_DAYS {
        return Err(AppError::Validation(
            "Choose a range of one year or less".into(),
        ));
    }
    let connection = db::open(db_path)?;
    attendance_repo::list_range(
        &connection,
        &from.format("%Y-%m-%d").to_string(),
        &to.format("%Y-%m-%d").to_string(),
    )
}

/// Today's board for reception: every active user with their latest record.
pub fn roster(db_path: &Path) -> Result<Vec<AttendanceRosterRow>, AppError> {
    let connection = db::open(db_path)?;
    let date = today();
    let mut rows = Vec::new();
    for user in user_repo::list(&connection)?
        .into_iter()
        .filter(|user| user.active)
    {
        let attendance = match attendance_repo::find_open(&connection, user.id)? {
            Some(open) => Some(open),
            None => attendance_repo::find_latest_on(&connection, user.id, &date)?,
        };
        rows.push(AttendanceRosterRow {
            user_id: user.id,
            username: user.username,
            full_name: user.full_name,
            role_code: user.role_code,
            role_label: user.role_label,
            attendance,
        });
    }
    Ok(rows)
}
