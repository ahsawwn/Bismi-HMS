//! Working-hours rows, attendance links and roster lookups for shifts.

use rusqlite::{params, Connection, OptionalExtension};

use super::MINUTES;
use crate::errors::AppError;
use crate::models::shift::ShiftWorkRow;

/// Every shift in a business-date range with its worked time, for attendance
/// and the shift-history report. Closed shifts use the stored total; open ones
/// count their sessions up to now.
pub fn work_rows(
    connection: &Connection,
    from: &str,
    to: &str,
    user_id: Option<i64>,
) -> Result<Vec<ShiftWorkRow>, AppError> {
    let sql = format!(
        "SELECT s.id, s.user_id, u.username, u.display_name, s.shift_type, s.business_date, \
           s.opened_at, s.closed_at, \
           CASE WHEN s.closed_at IS NOT NULL THEN \
             CASE WHEN s.close_reason = 'auto' THEN 'abandoned' ELSE 'closed' END \
           WHEN s.paused_at IS NOT NULL THEN 'paused' ELSE 'open' END, \
           s.close_reason, \
           CASE WHEN s.closed_at IS NOT NULL THEN COALESCE(s.total_worked_minutes, 0) \
             ELSE (SELECT COALESCE(SUM({MINUTES}), 0) FROM shift_sessions WHERE shift_id = s.id) END, \
           COALESCE(s.late_minutes, 0), s.scheduled_start_time, \
           (SELECT COUNT(*) FROM shift_sessions WHERE shift_id = s.id), \
           (SELECT COUNT(*) FROM shift_sessions WHERE shift_id = s.id AND ended_reason = 'paused') \
         FROM shifts s LEFT JOIN users u ON u.id = s.user_id \
         WHERE s.business_date BETWEEN ?1 AND ?2 AND (?3 IS NULL OR s.user_id = ?3) \
         ORDER BY s.business_date DESC, u.display_name, s.opened_at"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![from, to, user_id], |row| {
        Ok(ShiftWorkRow {
            shift_id: row.get(0)?,
            user_id: row.get(1)?,
            username: row.get(2)?,
            full_name: row.get(3)?,
            shift_type: row.get(4)?,
            business_date: row.get(5)?,
            opened_at: row.get(6)?,
            closed_at: row.get(7)?,
            status: row.get(8)?,
            close_reason: row.get(9)?,
            worked_minutes: row.get(10)?,
            late_minutes: row.get(11)?,
            scheduled_start_time: row.get(12)?,
            session_count: row.get(13)?,
            pause_count: row.get(14)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Links the user's open attendance record to the session just started.
pub fn link_attendance(connection: &Connection, user_id: i64, session_id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE attendance SET shift_session_id = ?2 \
         WHERE user_id = ?1 AND check_out_at IS NULL",
        params![user_id, session_id],
    )?;
    Ok(())
}

/// Roster start for the user's staff record on a date (`HH:MM`), skipping days off.
pub fn roster_start(connection: &Connection, user_id: i64, date: &str) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT r.start_time FROM duty_rosters r JOIN users u ON u.staff_id = r.staff_id \
             WHERE u.id = ?1 AND r.roster_date = ?2 AND r.shift_type != 'off' \
             AND r.start_time IS NOT NULL AND trim(r.start_time) != ''",
            params![user_id, date],
            |row| row.get(0),
        )
        .optional()?)
}
