//! Chat messages and read marks. Group membership lives in `groups`.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::chat::{ChatMessage, ChatUnread};

pub mod groups;

pub use groups::MEMBER;

/// A deleted message keeps its place, never its text (nor its quote's).
const SELECT: &str = "SELECT c.id, c.group_id, c.sender_id, su.display_name,
        CASE WHEN c.deleted_at IS NULL THEN c.body ELSE '' END,
        c.reply_to_id, ru.display_name,
        CASE WHEN rc.id IS NULL THEN NULL WHEN rc.deleted_at IS NULL THEN substr(rc.body, 1, 200) ELSE '' END,
        COALESCE(rc.deleted_at IS NOT NULL, 0),
        c.created_at, c.edited_at, c.deleted_at
   FROM chat_messages c
   JOIN users su ON su.id = c.sender_id
   LEFT JOIN chat_messages rc ON rc.id = c.reply_to_id
   LEFT JOIN users ru ON ru.id = rc.sender_id";

fn map(row: &Row<'_>) -> rusqlite::Result<ChatMessage> {
    Ok(ChatMessage {
        id: row.get(0)?,
        group_id: row.get(1)?,
        sender_id: row.get(2)?,
        sender_name: row.get(3)?,
        body: row.get(4)?,
        reply_to_id: row.get(5)?,
        reply_to_sender_name: row.get(6)?,
        reply_to_body: row.get(7)?,
        reply_to_deleted: row.get(8)?,
        created_at: row.get(9)?,
        edited_at: row.get(10)?,
        deleted_at: row.get(11)?,
    })
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<ChatMessage>, AppError> {
    Ok(connection.query_row(&format!("{SELECT} WHERE c.id = ?1"), params![id], map).optional()?)
}

/// Newest `limit` messages older than `before_id`, returned oldest first,
/// plus whether anything older remains.
pub fn page(
    connection: &Connection,
    group_id: i64,
    before_id: Option<i64>,
    limit: i64,
) -> Result<(Vec<ChatMessage>, bool), AppError> {
    let mut statement = connection.prepare(&format!(
        "{SELECT} WHERE c.group_id = ?1 AND (?2 IS NULL OR c.id < ?2) ORDER BY c.id DESC LIMIT ?3"
    ))?;
    let rows = statement.query_map(params![group_id, before_id, limit + 1], map)?;
    let mut messages = rows.collect::<Result<Vec<_>, _>>()?;
    let has_more = messages.len() as i64 > limit;
    messages.truncate(limit as usize);
    messages.reverse();
    Ok((messages, has_more))
}

pub fn insert(
    connection: &Connection,
    group_id: i64,
    sender_id: i64,
    body: &str,
    reply_to_id: Option<i64>,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO chat_messages (group_id, sender_id, body, reply_to_id) VALUES (?1, ?2, ?3, ?4)",
        params![group_id, sender_id, body, reply_to_id],
    )?;
    Ok(connection.last_insert_rowid())
}

/// Compare-and-set on the sender, liveness and the 15-minute window (the
/// trigger enforces the window again).
pub fn edit(connection: &Connection, id: i64, sender_id: i64, body: &str) -> Result<bool, AppError> {
    let changed = connection.execute(
        "UPDATE chat_messages SET body = ?3, edited_at = datetime('now')
          WHERE id = ?1 AND sender_id = ?2 AND deleted_at IS NULL
            AND datetime(created_at, '+15 minutes') >= datetime('now')",
        params![id, sender_id, body],
    )?;
    Ok(changed == 1)
}

pub fn soft_delete(connection: &Connection, id: i64, sender_id: i64) -> Result<bool, AppError> {
    let changed = connection.execute(
        "UPDATE chat_messages SET deleted_at = datetime('now')
          WHERE id = ?1 AND sender_id = ?2 AND deleted_at IS NULL
            AND datetime(created_at, '+1 minutes') >= datetime('now')",
        params![id, sender_id],
    )?;
    Ok(changed == 1)
}

/// Read marks only move forward, so an old tab cannot un-read newer messages.
pub fn mark_read(connection: &Connection, group_id: i64, user_id: i64, message_id: i64) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO chat_group_members_read (group_id, user_id, last_read_message_id, last_read_at)
         VALUES (?1, ?2, ?3, datetime('now'))
         ON CONFLICT (group_id, user_id) DO UPDATE SET
           last_read_message_id = MAX(COALESCE(last_read_message_id, 0), excluded.last_read_message_id),
           last_read_at = excluded.last_read_at",
        params![group_id, user_id, message_id],
    )?;
    Ok(())
}

/// Unread = live messages from others after my read mark (SQL, `g` and `?1`).
pub const UNREAD: &str = "(SELECT COUNT(*) FROM chat_messages c
    WHERE c.group_id = g.id AND c.sender_id <> ?1 AND c.deleted_at IS NULL
      AND c.id > COALESCE((SELECT cr.last_read_message_id FROM chat_group_members_read cr
                            WHERE cr.group_id = g.id AND cr.user_id = ?1), 0))";

pub fn unread_counts(connection: &Connection, user_id: i64) -> Result<Vec<ChatUnread>, AppError> {
    let mut statement = connection.prepare(&format!(
        "SELECT g.id, {UNREAD} FROM staff_groups g
          WHERE EXISTS (SELECT 1 FROM users u JOIN roles r ON r.code = u.role WHERE u.id = ?1 AND {MEMBER})
          ORDER BY g.id"
    ))?;
    let rows = statement.query_map(params![user_id], |row| {
        Ok(ChatUnread { group_id: row.get(0)?, unread_count: row.get(1)? })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
