//! SQL for one-time attendance QR tokens. Spending a token is one UPDATE whose
//! WHERE carries `used_at IS NULL AND expires_at > now` — never SELECT then UPDATE.

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;

/// What `consume` hands back about the token it spent.
#[derive(Debug, Clone)]
pub struct SpentToken {
    pub id: i64,
    pub device_id: String,
    pub issued_by: Option<i64>,
}

/// Why a token could not be spent, read back only to word the error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenProblem {
    Unknown,
    Used,
    Expired,
}

pub fn code_is_live(connection: &Connection, code: &str) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM qr_attendance_tokens \
         WHERE manual_code = ?1 AND used_at IS NULL AND expires_at > datetime('now'))",
        params![code],
        |row| row.get(0),
    )?)
}

/// Unused tokens that expired long ago carry nothing worth keeping.
pub fn purge_stale(connection: &Connection) -> Result<(), AppError> {
    connection.execute(
        "DELETE FROM qr_attendance_tokens WHERE used_at IS NULL \
         AND expires_at < datetime('now', '-10 minutes')",
        [],
    )?;
    Ok(())
}

/// A device shows one code at a time: once it refreshes, the code it showed
/// before keeps at most `grace_seconds` (a scan already in flight still lands).
pub fn cap_previous(connection: &Connection, device_id: &str, grace_seconds: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE qr_attendance_tokens SET expires_at = datetime('now', ?2) \
         WHERE displayed_on_device = ?1 AND used_at IS NULL \
           AND expires_at > datetime('now', ?2)",
        params![device_id, format!("+{grace_seconds} seconds")],
    )?;
    Ok(())
}

/// Returns `(id, created_at, expires_at)`.
pub fn insert(
    connection: &Connection,
    token: &str,
    code: &str,
    device_id: &str,
    issued_by: i64,
    ttl_seconds: i64,
) -> Result<(i64, String, String), AppError> {
    Ok(connection.query_row(
        "INSERT INTO qr_attendance_tokens \
           (token, manual_code, displayed_on_device, issued_by, expires_at) \
         VALUES (?1, ?2, ?3, ?4, datetime('now', ?5)) \
         RETURNING id, created_at, expires_at",
        params![token, code, device_id, issued_by, format!("+{ttl_seconds} seconds")],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?)
}

/// The atomic spend. `by_code` matches the 6-digit manual code instead of the
/// token. `None` = nothing live matched (used, expired or unknown).
pub fn consume(
    connection: &Connection,
    proof: &str,
    by_code: bool,
    user_id: i64,
    action: &str,
    client_ip: &str,
) -> Result<Option<SpentToken>, AppError> {
    let column = if by_code { "manual_code" } else { "token" };
    let sql = format!(
        "UPDATE qr_attendance_tokens \
         SET used_at = datetime('now'), used_by_user_id = ?2, action = ?3, client_ip = ?4 \
         WHERE id = (SELECT id FROM qr_attendance_tokens WHERE {column} = ?1 \
                     AND used_at IS NULL AND expires_at > datetime('now') \
                     ORDER BY id DESC LIMIT 1) \
           AND used_at IS NULL AND expires_at > datetime('now') \
         RETURNING id, displayed_on_device, issued_by"
    );
    Ok(connection
        .query_row(&sql, params![proof, user_id, action, client_ip], |row| {
            Ok(SpentToken { id: row.get(0)?, device_id: row.get(1)?, issued_by: row.get(2)? })
        })
        .optional()?)
}

/// Read-only: is this proof live right now? Used before asking the phone to
/// choose an action, so a dead code fails before the question.
pub fn problem_with(connection: &Connection, proof: &str, by_code: bool) -> Result<Option<TokenProblem>, AppError> {
    let column = if by_code { "manual_code" } else { "token" };
    let sql = format!(
        "SELECT used_at IS NOT NULL, expires_at <= datetime('now') FROM qr_attendance_tokens \
         WHERE {column} = ?1 ORDER BY (used_at IS NULL AND expires_at > datetime('now')) DESC, id DESC LIMIT 1"
    );
    let row: Option<(bool, bool)> = connection
        .query_row(&sql, params![proof], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?;
    Ok(match row {
        None => Some(TokenProblem::Unknown),
        Some((true, _)) => Some(TokenProblem::Used),
        Some((false, true)) => Some(TokenProblem::Expired),
        Some((false, false)) => None,
    })
}

pub fn record_code_failure(connection: &Connection, user_id: i64) -> Result<(), AppError> {
    connection.execute("INSERT INTO qr_code_failures (user_id) VALUES (?1)", params![user_id])?;
    Ok(())
}

pub fn recent_code_failures(connection: &Connection, user_id: i64) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM qr_code_failures \
         WHERE user_id = ?1 AND failed_at > datetime('now', '-10 minutes')",
        params![user_id],
        |row| row.get(0),
    )?)
}
