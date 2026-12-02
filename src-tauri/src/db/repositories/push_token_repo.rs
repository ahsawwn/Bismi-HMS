use rusqlite::{params, Connection};

use crate::errors::AppError;

/// One phone per session and one session per phone: the newest pairing wins.
pub fn save(
    connection: &mut Connection,
    session_token: &str,
    device_token: &str,
) -> Result<(), AppError> {
    let transaction = connection.transaction()?;
    transaction.execute(
        "DELETE FROM push_tokens WHERE device_token = ?1 OR session_token = ?2",
        params![device_token, session_token],
    )?;
    transaction.execute(
        "INSERT INTO push_tokens (device_token, session_token) VALUES (?1, ?2)",
        params![device_token, session_token],
    )?;
    transaction.commit()?;
    Ok(())
}

/// Expired sessions count until they are purged: the phone then learns that it
/// is signed out and says so, instead of silently missing calls.
pub fn for_user(connection: &Connection, user_id: i64) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT p.device_token FROM push_tokens p \
         JOIN sessions s ON s.token = p.session_token WHERE s.user_id = ?1",
    )?;
    let rows = statement.query_map(params![user_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn delete(connection: &Connection, device_token: &str) -> Result<(), AppError> {
    connection.execute(
        "DELETE FROM push_tokens WHERE device_token = ?1",
        params![device_token],
    )?;
    Ok(())
}
