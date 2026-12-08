//! Reception's board and the admin's date-range listing.

use std::path::Path;

use chrono::NaiveDate;

use crate::db::{self, repositories::attendance_repo, repositories::user_repo};
use crate::errors::AppError;
use crate::models::attendance::{AttendanceRange, AttendanceRecord, AttendanceRosterRow};

use super::today;

const MAX_RANGE_DAYS: i64 = 366;

fn parse_date(value: &str, field: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::Validation(format!("{field} must be a YYYY-MM-DD date")))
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
