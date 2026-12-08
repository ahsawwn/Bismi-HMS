//! Append-only attendance timeline (`attendance_events`); triggers refuse
//! UPDATE and DELETE.

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;

pub struct NewEvent<'a> {
    pub user_id: i64,
    pub event_type: &'a str,
    pub method: &'a str,
    pub qr_token_id: Option<i64>,
    pub shift_id: Option<i64>,
    pub metadata: Option<String>,
}

/// One timeline entry: `(event_type, event_at)` (UTC `YYYY-MM-DD HH:MM:SS`).
pub type EventRow = (String, String);

pub fn insert(connection: &Connection, event: &NewEvent<'_>) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "INSERT INTO attendance_events \
           (user_id, event_type, method, qr_token_id, shift_id, metadata) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6) RETURNING id",
        params![
            event.user_id,
            event.event_type,
            event.method,
            event.qr_token_id,
            event.shift_id,
            event.metadata
        ],
        |row| row.get(0),
    )?)
}

/// The user's events at or after `since` (UTC), oldest first.
pub fn since(connection: &Connection, user_id: i64, since: &str) -> Result<Vec<EventRow>, AppError> {
    let mut statement = connection.prepare(
        "SELECT event_type, event_at FROM attendance_events \
         WHERE user_id = ?1 AND event_at >= ?2 ORDER BY event_at, id",
    )?;
    let rows = statement
        .query_map(params![user_id, since], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Is the user's latest pause/resume since `since` a pause?
pub fn is_paused_since(connection: &Connection, user_id: i64, since: &str) -> Result<bool, AppError> {
    let last: Option<String> = connection
        .query_row(
            "SELECT event_type FROM attendance_events \
             WHERE user_id = ?1 AND event_at >= ?2 AND event_type IN ('pause','resume') \
             ORDER BY event_at DESC, id DESC LIMIT 1",
            params![user_id, since],
            |row| row.get(0),
        )
        .optional()?;
    Ok(last.as_deref() == Some("pause"))
}
