//! Writes that end or pause a shift, and removal of a mistaken open one.

use rusqlite::{params, Connection};

use super::{expected_cash, find_by_id};
use crate::errors::AppError;
#[cfg(test)]
use crate::models::shift::CloseShift;
use crate::models::shift::Shift;

#[cfg(test)]
pub fn close(connection: &Connection, input: &CloseShift, closed_by: &str) -> Result<Shift, AppError> {
    let notes = input.notes.as_deref();
    close_with(connection, input.shift_id, Some(input.actual_cash_paise), notes, closed_by, "closed")
}

/// Final close. `actual` is None only for the stale-shift sweep, which has
/// nobody to count the drawer. Worked minutes are summed from the sessions,
/// which the caller has already ended.
pub fn close_with(
    connection: &Connection,
    shift_id: i64,
    actual: Option<i64>,
    notes: Option<&str>,
    closed_by: &str,
    reason: &str,
) -> Result<Shift, AppError> {
    connection.execute(
        "UPDATE shifts SET closed_at = datetime('now'), closed_by = ?2, \
         closing_cash_expected_paise = ?3, closing_cash_actual_paise = ?4, notes = ?5, \
         close_reason = ?6, paused_at = NULL, \
         total_worked_minutes = (SELECT COALESCE(SUM(CAST((julianday(ended_at) \
           - julianday(started_at)) * 24 * 60 AS INTEGER)), 0) \
           FROM shift_sessions WHERE shift_id = ?1 AND ended_at IS NOT NULL) \
         WHERE id = ?1 AND closed_at IS NULL",
        params![shift_id, closed_by, expected_cash(connection, shift_id)?, actual, notes, reason],
    )?;
    find_by_id(connection, shift_id)?.ok_or_else(|| AppError::NotFound("closed shift".into()))
}

/// `reason` None clears the pause (resume).
pub fn set_paused(
    connection: &Connection,
    shift_id: i64,
    reason: Option<&str>,
    paused_by: Option<&str>,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE shifts SET paused_at = CASE WHEN ?2 IS NULL THEN NULL ELSE datetime('now') END, \
         pause_reason = ?2, paused_by = ?3 WHERE id = ?1 AND closed_at IS NULL",
        params![shift_id, reason, paused_by],
    )?;
    Ok(())
}

/// Records that would be orphaned if an open shift were removed.
pub fn linked_count(connection: &Connection, shift_id: i64) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT (SELECT COUNT(*) FROM visits WHERE shift_id = ?1) \
              + (SELECT COUNT(*) FROM expenses WHERE shift_id = ?1) \
              + (SELECT COUNT(*) FROM payments WHERE shift_id = ?1)",
        params![shift_id],
        |row| row.get(0),
    )?)
}

/// Sessions go with a mistaken open shift; the shift row is deleted after.
pub fn delete(connection: &Connection, shift_id: i64) -> Result<bool, AppError> {
    connection.execute(
        "UPDATE attendance SET shift_session_id = NULL WHERE shift_session_id IN \
         (SELECT id FROM shift_sessions WHERE shift_id = ?1)",
        params![shift_id],
    )?;
    connection.execute("DELETE FROM shift_sessions WHERE shift_id = ?1", params![shift_id])?;
    Ok(connection.execute(
        "DELETE FROM shifts WHERE id = ?1 AND closed_at IS NULL",
        params![shift_id],
    )? > 0)
}

pub fn open_visit_ids(connection: &Connection, shift_id: i64) -> Result<Vec<i64>, AppError> {
    let mut statement = connection
        .prepare("SELECT id FROM visits WHERE shift_id = ?1 AND status = 'open' ORDER BY id")?;
    let ids = statement.query_map(params![shift_id], |row| row.get(0))?;
    Ok(ids.collect::<Result<Vec<_>, _>>()?)
}
