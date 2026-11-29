use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;

/// Wrong guesses allowed before a code stops working.
pub const MAX_FAILED_ATTEMPTS: i64 = 5;

/// Expires every live code for the user, so only the newest one works.
pub fn expire_live(connection: &Connection, user_id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE shift_close_otps SET expires_at = datetime('now') \
         WHERE user_id = ?1 AND used_at IS NULL AND expires_at > datetime('now')",
        params![user_id],
    )?;
    Ok(())
}

/// Inserts a code valid for `minutes`; returns (id, expires_at).
pub fn create(
    connection: &Connection,
    user_id: i64,
    code: &str,
    created_by: i64,
    minutes: i64,
) -> Result<(i64, String), AppError> {
    let modifier = format!("+{minutes} minutes");
    Ok(connection.query_row(
        "INSERT INTO shift_close_otps (user_id, otp_code, expires_at, created_by) \
         VALUES (?1, ?2, datetime('now', ?3), ?4) RETURNING id, expires_at",
        params![user_id, code, modifier, created_by],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?)
}

/// Atomic single-use consume: only an unused, unexpired, un-burned code for
/// this user matches, and the same UPDATE marks it used. Returns its id.
pub fn consume(connection: &Connection, user_id: i64, code: &str) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "UPDATE shift_close_otps SET used_at = datetime('now') \
             WHERE user_id = ?1 AND otp_code = ?2 AND used_at IS NULL \
               AND expires_at > datetime('now') AND failed_attempts < ?3 \
             RETURNING id",
            params![user_id, code, MAX_FAILED_ATTEMPTS],
            |row| row.get(0),
        )
        .optional()?)
}

/// Counts a wrong guess against the user's live code(s).
pub fn record_failure(connection: &Connection, user_id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE shift_close_otps SET failed_attempts = failed_attempts + 1 \
         WHERE user_id = ?1 AND used_at IS NULL AND expires_at > datetime('now')",
        params![user_id],
    )?;
    Ok(())
}
