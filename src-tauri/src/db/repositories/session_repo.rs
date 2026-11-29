use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;
use crate::models::session::SessionRecord;

pub fn create(connection: &Connection, record: &SessionRecord) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO sessions (token, user_id, created_at, expires_at, last_seen_at) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            record.token,
            record.user_id,
            record.created_at,
            record.expires_at,
            record.last_seen_at,
        ],
    )?;
    Ok(())
}

pub fn find(connection: &Connection, token: &str) -> Result<Option<SessionRecord>, AppError> {
    Ok(connection
        .query_row(
            "SELECT token, user_id, created_at, expires_at, last_seen_at \
             FROM sessions WHERE token = ?1",
            params![token],
            |row| {
                Ok(SessionRecord {
                    token: row.get(0)?,
                    user_id: row.get(1)?,
                    created_at: row.get(2)?,
                    expires_at: row.get(3)?,
                    last_seen_at: row.get(4)?,
                })
            },
        )
        .optional()?)
}

pub fn touch(
    connection: &Connection,
    token: &str,
    seen_at: &str,
    expires_at: &str,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE sessions SET last_seen_at = ?2, expires_at = ?3 WHERE token = ?1",
        params![token, seen_at, expires_at],
    )?;
    Ok(())
}

pub fn delete(connection: &Connection, token: &str) -> Result<(), AppError> {
    connection.execute("DELETE FROM sessions WHERE token = ?1", params![token])?;
    Ok(())
}

pub fn delete_for_user(connection: &Connection, user_id: i64) -> Result<(), AppError> {
    connection.execute("DELETE FROM sessions WHERE user_id = ?1", params![user_id])?;
    Ok(())
}

pub fn delete_expired(connection: &Connection, now: &str) -> Result<(), AppError> {
    connection.execute(
        "DELETE FROM sessions WHERE expires_at <= ?1 OR created_at <= datetime(?1, '-7 days')",
        params![now],
    )?;
    Ok(())
}

pub fn set_client_ip(connection: &Connection, token: &str, ip: &str) -> Result<(), AppError> {
    connection.execute(
        "UPDATE sessions SET last_client_ip = ?2 WHERE token = ?1",
        params![token, ip],
    )?;
    Ok(())
}

pub fn client_ip(connection: &Connection, token: &str) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT last_client_ip FROM sessions WHERE token = ?1",
            params![token],
            |row| row.get::<_, Option<String>>(0),
        )
        .optional()?
        .flatten())
}
