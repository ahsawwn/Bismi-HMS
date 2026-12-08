//! Reads and writes behind shift recovery: which shifts lost their worker
//! (signed out everywhere), and notes on a session ended by sign-out.

use rusqlite::{params, Connection};

use crate::errors::AppError;

/// Same rule as `session_service::validate_token`: not past `expires_at` and
/// younger than the 7-day hard cap. `now` is UTC `YYYY-MM-DD HH:MM:SS`.
const LIVE_LOGIN: &str = "SELECT 1 FROM sessions l WHERE l.user_id = s.user_id \
     AND l.expires_at > ?1 AND l.created_at > datetime(?1, '-7 days')";

/// Live sign-ins of one user on any device.
pub fn live_login_count(connection: &Connection, user_id: i64, now: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM sessions WHERE user_id = ?1 AND expires_at > ?2 \
         AND created_at > datetime(?2, '-7 days')",
        params![user_id, now],
        |row| row.get(0),
    )?)
}

/// Open, unpaused shifts with a running session whose owner is signed in
/// nowhere (their sessions expired or were revoked).
pub fn running_without_login(connection: &Connection, now: &str) -> Result<Vec<i64>, AppError> {
    let sql = format!(
        "SELECT s.id FROM shifts s \
         JOIN shift_sessions r ON r.shift_id = s.id AND r.ended_at IS NULL \
         WHERE s.closed_at IS NULL AND s.paused_at IS NULL AND s.user_id IS NOT NULL \
         AND NOT EXISTS ({LIVE_LOGIN}) ORDER BY s.id"
    );
    let mut statement = connection.prepare(&sql)?;
    let ids = statement.query_map(params![now], |row| row.get(0))?;
    Ok(ids.collect::<Result<Vec<i64>, _>>()?)
}

pub fn set_session_note(connection: &Connection, session_id: i64, note: &str) -> Result<(), AppError> {
    connection.execute(
        "UPDATE shift_sessions SET notes = ?2 WHERE id = ?1",
        params![session_id, note],
    )?;
    Ok(())
}
