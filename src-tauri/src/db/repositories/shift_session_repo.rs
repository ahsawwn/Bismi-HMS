use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::shift::ShiftSession;

mod oversight;
mod work;
pub use oversight::*;
pub use work::*;

const COLUMNS: &str = "id, shift_id, user_id, started_at, ended_at, ended_reason, \
                       opening_cash_paise, closing_cash_paise, notes";

/// Minutes of one session; a running one counts up to now.
pub(crate) const MINUTES: &str = "CAST((julianday(COALESCE(ended_at, datetime('now'))) \
                       - julianday(started_at)) * 24 * 60 AS INTEGER)";

fn map_row(row: &Row<'_>) -> rusqlite::Result<ShiftSession> {
    Ok(ShiftSession {
        id: row.get(0)?,
        shift_id: row.get(1)?,
        user_id: row.get(2)?,
        started_at: row.get(3)?,
        ended_at: row.get(4)?,
        ended_reason: row.get(5)?,
        opening_cash_paise: row.get(6)?,
        closing_cash_paise: row.get(7)?,
        notes: row.get(8)?,
    })
}

pub fn start(
    connection: &Connection,
    shift_id: i64,
    user_id: i64,
    opening_cash_paise: Option<i64>,
) -> Result<ShiftSession, AppError> {
    connection.execute(
        "INSERT INTO shift_sessions (shift_id, user_id, opening_cash_paise) VALUES (?1, ?2, ?3)",
        params![shift_id, user_id, opening_cash_paise],
    )?;
    let id = connection.last_insert_rowid();
    let sql = format!("SELECT {COLUMNS} FROM shift_sessions WHERE id = ?1");
    Ok(connection.query_row(&sql, params![id], map_row)?)
}

/// The session the user is working in right now, if any.
pub fn running_for_user(connection: &Connection, user_id: i64) -> Result<Option<ShiftSession>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM shift_sessions WHERE user_id = ?1 AND ended_at IS NULL");
    Ok(connection.query_row(&sql, params![user_id], map_row).optional()?)
}

pub fn running_for_shift(connection: &Connection, shift_id: i64) -> Result<Option<ShiftSession>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM shift_sessions WHERE shift_id = ?1 AND ended_at IS NULL");
    Ok(connection.query_row(&sql, params![shift_id], map_row).optional()?)
}

pub fn user_id_for(connection: &Connection, username: &str) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row("SELECT id FROM users WHERE username = ?1", params![username], |row| row.get(0))
        .optional()?)
}

pub fn end(
    connection: &Connection,
    session_id: i64,
    reason: &str,
    closing_cash_paise: Option<i64>,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE shift_sessions SET ended_at = datetime('now'), ended_reason = ?2, \
         closing_cash_paise = ?3 WHERE id = ?1 AND ended_at IS NULL",
        params![session_id, reason, closing_cash_paise],
    )?;
    Ok(())
}

pub fn list_for_shift(connection: &Connection, shift_id: i64) -> Result<Vec<ShiftSession>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM shift_sessions WHERE shift_id = ?1 ORDER BY id");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![shift_id], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// (worked minutes so far, number of pauses) for one shift.
pub fn totals_for_shift(connection: &Connection, shift_id: i64) -> Result<(i64, i64), AppError> {
    let sql = format!(
        "SELECT COALESCE(SUM({MINUTES}), 0), \
         COALESCE(SUM(CASE WHEN ended_reason = 'paused' THEN 1 ELSE 0 END), 0) \
         FROM shift_sessions WHERE shift_id = ?1"
    );
    Ok(connection.query_row(&sql, params![shift_id], |row| Ok((row.get(0)?, row.get(1)?)))?)
}

/// Open shifts opened more than `hours` ago (SQLite UTC stamps).
pub fn stale_shift_ids(connection: &Connection, hours: i64) -> Result<Vec<i64>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id FROM shifts WHERE closed_at IS NULL \
         AND julianday(opened_at) < julianday('now') - (?1 / 24.0) ORDER BY id",
    )?;
    let ids = statement.query_map(params![hours], |row| row.get(0))?;
    Ok(ids.collect::<Result<Vec<_>, _>>()?)
}

