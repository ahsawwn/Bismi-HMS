use rusqlite::{params, Connection, Row};

use crate::errors::AppError;
use crate::models::notification::{AppNotification, NewNotification};

const COLUMNS: &str = "id, user_id, sender_user_id, kind, title, body, payload, \
                       scheduled_for, read_at, created_at";

fn map_row(row: &Row<'_>) -> rusqlite::Result<AppNotification> {
    let payload: String = row.get(6)?;
    Ok(AppNotification {
        id: row.get(0)?,
        user_id: row.get(1)?,
        sender_user_id: row.get(2)?,
        kind: row.get(3)?,
        title: row.get(4)?,
        body: row.get(5)?,
        payload: serde_json::from_str(&payload).unwrap_or(serde_json::Value::Null),
        scheduled_for: row.get(7)?,
        read_at: row.get(8)?,
        created_at: row.get(9)?,
    })
}

/// Inserts a row and reports whether it is already due (scheduled <= now).
pub fn insert(
    connection: &Connection,
    input: &NewNotification,
) -> Result<(AppNotification, bool), AppError> {
    connection.execute(
        "INSERT INTO notification_queue \
         (user_id, sender_user_id, kind, title, body, payload, scheduled_for) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, COALESCE(?7, datetime('now')))",
        params![
            input.user_id,
            input.sender_user_id,
            input.kind,
            input.title,
            input.body,
            input.payload.to_string(),
            input.scheduled_for,
        ],
    )?;
    let id = connection.last_insert_rowid();
    let row = connection.query_row(
        &format!("SELECT {COLUMNS}, scheduled_for <= datetime('now') FROM notification_queue WHERE id = ?1"),
        params![id],
        |row| Ok((map_row(row)?, row.get::<_, bool>(10)?)),
    )?;
    Ok(row)
}

pub fn mark_delivered(connection: &Connection, id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE notification_queue SET delivered_at = datetime('now') \
         WHERE id = ?1 AND delivered_at IS NULL",
        params![id],
    )?;
    Ok(())
}

/// Scheduled rows whose time has come but that were never pushed.
pub fn due_undelivered(connection: &Connection) -> Result<Vec<AppNotification>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM notification_queue \
         WHERE delivered_at IS NULL AND scheduled_for <= datetime('now') \
         ORDER BY scheduled_for ASC, id ASC LIMIT 200"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Unread first, then read; newest first within each; only rows already due.
pub fn list_for_user(
    connection: &Connection,
    user_id: i64,
    limit: i64,
    before_id: Option<i64>,
) -> Result<Vec<AppNotification>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM notification_queue \
         WHERE user_id = ?1 AND scheduled_for <= datetime('now') \
           AND (?2 IS NULL OR id < ?2) \
         ORDER BY (read_at IS NULL) DESC, scheduled_for DESC, id DESC LIMIT ?3"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![user_id, before_id, limit], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn unread_count(connection: &Connection, user_id: i64) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM notification_queue \
         WHERE user_id = ?1 AND read_at IS NULL AND scheduled_for <= datetime('now')",
        params![user_id],
        |row| row.get(0),
    )?)
}

pub fn mark_read(connection: &Connection, id: i64, user_id: i64) -> Result<bool, AppError> {
    let changed = connection.execute(
        "UPDATE notification_queue SET read_at = datetime('now') \
         WHERE id = ?1 AND user_id = ?2 AND read_at IS NULL",
        params![id, user_id],
    )?;
    Ok(changed > 0)
}

/// Staff calls (normal and urgent) this sender made in the window. A role call
/// writes one row per recipient under one `callId`, and counts once.
pub fn recent_calls(
    connection: &Connection,
    sender_user_id: i64,
    seconds: i64,
) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(DISTINCT COALESCE(json_extract(payload, '$.callId'), 'row-' || id)) \
         FROM notification_queue \
         WHERE sender_user_id = ?1 AND kind IN ('staff_call', 'staff_call_urgent') \
           AND created_at > datetime('now', ?2)",
        params![sender_user_id, format!("-{seconds} seconds")],
        |row| row.get(0),
    )?)
}

/// An unread row of the same user/kind/merge key created in the last
/// `window_seconds` — the target for de-duplicating repeated roster edits.
pub fn find_mergeable(
    connection: &Connection,
    user_id: i64,
    kind: &str,
    merge_key: &str,
    window_seconds: i64,
) -> Result<Option<i64>, AppError> {
    use rusqlite::OptionalExtension;
    Ok(connection
        .query_row(
            "SELECT id FROM notification_queue \
             WHERE user_id = ?1 AND kind = ?2 AND read_at IS NULL \
               AND json_extract(payload, '$.mergeKey') = ?3 \
               AND created_at >= datetime('now', ?4) \
             ORDER BY id DESC LIMIT 1",
            params![
                user_id,
                kind,
                merge_key,
                format!("-{window_seconds} seconds")
            ],
            |row| row.get(0),
        )
        .optional()?)
}

/// Rewrites a mergeable row in place and reports whether it is now due. The
/// row becomes undelivered again so the caller (or the worker) re-pushes it.
pub fn replace_content(
    connection: &Connection,
    id: i64,
    input: &NewNotification,
) -> Result<(AppNotification, bool), AppError> {
    connection.execute(
        "UPDATE notification_queue SET sender_user_id = ?2, title = ?3, body = ?4, payload = ?5, \
         scheduled_for = COALESCE(?6, datetime('now')), delivered_at = NULL WHERE id = ?1",
        params![
            id,
            input.sender_user_id,
            input.title,
            input.body,
            input.payload.to_string(),
            input.scheduled_for,
        ],
    )?;
    let row = connection.query_row(
        &format!("SELECT {COLUMNS}, scheduled_for <= datetime('now') FROM notification_queue WHERE id = ?1"),
        params![id],
        |row| Ok((map_row(row)?, row.get::<_, bool>(10)?)),
    )?;
    Ok(row)
}

/// Whether the user was ever told about this subject (`payload.<key> = id`).
pub fn exists_about(
    connection: &Connection,
    user_id: i64,
    kind: &str,
    key: &str,
    id: i64,
) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM notification_queue \
         WHERE user_id = ?1 AND kind = ?2 AND json_extract(payload, ?3) = ?4)",
        params![user_id, kind, format!("$.{key}"), id],
        |row| row.get(0),
    )?)
}

/// Marks every user's row about a subject read once nobody needs to act on it.
pub fn mark_read_about(
    connection: &Connection,
    kind: &str,
    key: &str,
    id: i64,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE notification_queue SET read_at = datetime('now') \
         WHERE kind = ?1 AND read_at IS NULL AND json_extract(payload, ?2) = ?3",
        params![kind, format!("$.{key}"), id],
    )?;
    Ok(())
}
