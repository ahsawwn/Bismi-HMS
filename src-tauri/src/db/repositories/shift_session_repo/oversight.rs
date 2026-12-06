//! Admin shift oversight: who is on duty, whose drawer an admin's money goes
//! to, and the role and cash variance behind the shift-history table.

use std::collections::HashMap;

use rusqlite::{params, Connection, OptionalExtension};

use super::{map_row, COLUMNS, MINUTES};
use crate::errors::AppError;
use crate::models::shift::{ActiveShiftRow, ShiftSession};

pub fn is_admin(connection: &Connection, user_id: i64) -> Result<bool, AppError> {
    let role: Option<String> = connection
        .query_row("SELECT role FROM users WHERE id = ?1", params![user_id], |row| row.get(0))
        .optional()?;
    Ok(role.as_deref() == Some("admin"))
}

/// The running session an admin without a shift posts money to: reception's
/// first, then any other role's, newest first. None when nobody is working.
pub fn cashier_session(connection: &Connection) -> Result<Option<ShiftSession>, AppError> {
    let columns = COLUMNS
        .split(", ")
        .map(|column| format!("ss.{}", column.trim()))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT {columns} FROM shift_sessions ss \
         JOIN shifts s ON s.id = ss.shift_id AND s.closed_at IS NULL \
         LEFT JOIN users u ON u.id = ss.user_id \
         WHERE ss.ended_at IS NULL \
         ORDER BY CASE u.role WHEN 'reception' THEN 0 WHEN 'admin' THEN 2 ELSE 1 END, ss.id DESC \
         LIMIT 1"
    );
    Ok(connection.query_row(&sql, [], map_row).optional()?)
}

/// Every open or paused shift with its live worked time.
pub fn active_rows(connection: &Connection) -> Result<Vec<ActiveShiftRow>, AppError> {
    let sql = format!(
        "SELECT s.id, s.user_id, u.username, u.display_name, u.role, s.shift_type, s.business_date, \
           s.opened_at, CASE WHEN s.paused_at IS NOT NULL THEN 'paused' ELSE 'open' END, \
           s.paused_at, s.pause_reason, s.paused_by, \
           (SELECT COALESCE(SUM({MINUTES}), 0) FROM shift_sessions WHERE shift_id = s.id), \
           (SELECT started_at FROM shift_sessions WHERE shift_id = s.id AND ended_at IS NULL), \
           COALESCE(s.late_minutes, 0), \
           (SELECT COUNT(*) FROM shift_sessions WHERE shift_id = s.id) \
         FROM shifts s LEFT JOIN users u ON u.id = s.user_id \
         WHERE s.closed_at IS NULL ORDER BY s.opened_at"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], |row| {
        Ok(ActiveShiftRow {
            shift_id: row.get(0)?,
            user_id: row.get(1)?,
            username: row.get(2)?,
            full_name: row.get(3)?,
            role: row.get(4)?,
            shift_type: row.get(5)?,
            business_date: row.get(6)?,
            opened_at: row.get(7)?,
            status: row.get(8)?,
            paused_at: row.get(9)?,
            pause_reason: row.get(10)?,
            paused_by: row.get(11)?,
            worked_minutes: row.get(12)?,
            running_since: row.get(13)?,
            late_minutes: row.get(14)?,
            session_count: row.get(15)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Owner's role and counted − expected cash, keyed by shift id.
pub type RoleVariance = HashMap<i64, (Option<String>, Option<i64>)>;

/// Shift id → (owner's role, counted − expected cash) over a business-date range.
pub fn role_and_variance(
    connection: &Connection,
    from: &str,
    to: &str,
) -> Result<RoleVariance, AppError> {
    let mut statement = connection.prepare(
        "SELECT s.id, u.role, s.closing_cash_actual_paise - s.closing_cash_expected_paise \
         FROM shifts s LEFT JOIN users u ON u.id = s.user_id \
         WHERE s.business_date BETWEEN ?1 AND ?2",
    )?;
    let rows = statement.query_map(params![from, to], |row| {
        Ok((row.get::<_, i64>(0)?, (row.get(1)?, row.get(2)?)))
    })?;
    Ok(rows.collect::<Result<HashMap<_, _>, _>>()?)
}

/// Username and full name of a user, for labelling whose drawer money goes to.
pub fn user_names(connection: &Connection, user_id: i64) -> Result<Option<(String, Option<String>)>, AppError> {
    Ok(connection
        .query_row(
            "SELECT username, display_name FROM users WHERE id = ?1",
            params![user_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}
