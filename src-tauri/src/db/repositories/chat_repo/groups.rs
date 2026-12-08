//! Chat groups (the `staff_groups` of migration 038) and who is in them.

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;
use crate::models::chat::{ChatGroup, ChatMember, ChatUserOption};

use super::UNREAD;

/// The one membership rule, as SQL over `users u JOIN roles r` and group `g`:
/// an active login whose role profile is a role group's role, or a member row
/// of any other group.
pub const MEMBER: &str = "u.active = 1 AND r.active = 1 AND (
       (g.group_type = 'role' AND r.profile = g.role)
    OR (g.group_type <> 'role' AND EXISTS (SELECT 1 FROM staff_group_members m
                                            WHERE m.group_id = g.id AND m.user_id = u.id)))";

pub struct GroupRow {
    pub id: i64,
    pub name: String,
    pub group_type: String,
    pub created_by: Option<i64>,
}

pub fn find(connection: &Connection, group_id: i64) -> Result<Option<GroupRow>, AppError> {
    Ok(connection
        .query_row(
            "SELECT id, name, group_type, created_by FROM staff_groups WHERE id = ?1",
            params![group_id],
            |row| Ok(GroupRow { id: row.get(0)?, name: row.get(1)?, group_type: row.get(2)?, created_by: row.get(3)? }),
        )
        .optional()?)
}

pub fn is_member(connection: &Connection, group_id: i64, user_id: i64) -> Result<bool, AppError> {
    Ok(connection.query_row(
        &format!(
            "SELECT EXISTS(SELECT 1 FROM staff_groups g, users u JOIN roles r ON r.code = u.role
                            WHERE g.id = ?1 AND u.id = ?2 AND {MEMBER})"
        ),
        params![group_id, user_id],
        |row| row.get(0),
    )?)
}

pub fn members(connection: &Connection, group_id: i64) -> Result<Vec<ChatMember>, AppError> {
    let mut statement = connection.prepare(&format!(
        "SELECT u.id, u.display_name, r.profile, r.label
           FROM staff_groups g, users u JOIN roles r ON r.code = u.role
          WHERE g.id = ?1 AND {MEMBER} ORDER BY u.display_name COLLATE NOCASE"
    ))?;
    let rows = statement.query_map(params![group_id], |row| {
        Ok(ChatMember { user_id: row.get(0)?, full_name: row.get(1)?, role: row.get(2)?, role_label: row.get(3)? })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Groups `?1` belongs to, most recently active first. `can_manage` is
/// filled in by the service.
pub fn for_user(connection: &Connection, user_id: i64) -> Result<Vec<ChatGroup>, AppError> {
    let mut statement = connection.prepare(&format!(
        "SELECT g.id, g.name, g.description, g.group_type, g.role, g.ward_id, g.created_by,
                (SELECT COUNT(*) FROM users u JOIN roles r ON r.code = u.role WHERE {MEMBER}),
                {UNREAD},
                lm.id, lm.created_at,
                CASE WHEN lm.id IS NULL THEN NULL WHEN lm.deleted_at IS NULL THEN substr(lm.body, 1, 120)
                     ELSE 'Message deleted' END,
                lu.display_name
           FROM staff_groups g
           LEFT JOIN chat_messages lm ON lm.id = (SELECT MAX(x.id) FROM chat_messages x WHERE x.group_id = g.id)
           LEFT JOIN users lu ON lu.id = lm.sender_id
          WHERE EXISTS (SELECT 1 FROM users u JOIN roles r ON r.code = u.role WHERE u.id = ?1 AND {MEMBER})
          ORDER BY lm.id IS NULL, lm.id DESC, g.name COLLATE NOCASE"
    ))?;
    let rows = statement.query_map(params![user_id], |row| {
        Ok(ChatGroup {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            group_type: row.get(3)?,
            role: row.get(4)?,
            ward_id: row.get(5)?,
            created_by: row.get(6)?,
            member_count: row.get(7)?,
            unread_count: row.get(8)?,
            last_message_id: row.get(9)?,
            last_message_at: row.get(10)?,
            last_message_preview: row.get(11)?,
            last_sender_name: row.get(12)?,
            can_manage: false,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn name_taken(connection: &Connection, name: &str) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM staff_groups WHERE name = ?1 COLLATE NOCASE)",
        params![name],
        |row| row.get(0),
    )?)
}

#[allow(clippy::too_many_arguments)]
pub fn insert(
    connection: &Connection,
    name: &str,
    description: Option<&str>,
    group_type: &str,
    role: Option<&str>,
    ward_id: Option<i64>,
    created_by: i64,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO staff_groups (name, description, group_type, role, ward_id, created_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![name, description, group_type, role, ward_id, created_by],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn add_member(connection: &Connection, group_id: i64, user_id: i64) -> Result<(), AppError> {
    connection.execute(
        "INSERT OR IGNORE INTO staff_group_members (group_id, user_id) VALUES (?1, ?2)",
        params![group_id, user_id],
    )?;
    Ok(())
}

pub fn remove_member(connection: &Connection, group_id: i64, user_id: i64) -> Result<bool, AppError> {
    let removed = connection.execute(
        "DELETE FROM staff_group_members WHERE group_id = ?1 AND user_id = ?2",
        params![group_id, user_id],
    )?;
    Ok(removed == 1)
}

/// Active logins anyone may add to a group.
pub fn user_options(connection: &Connection) -> Result<Vec<ChatUserOption>, AppError> {
    let mut statement = connection.prepare(
        "SELECT u.id, u.display_name, r.profile, r.label FROM users u JOIN roles r ON r.code = u.role
          WHERE u.active = 1 AND r.active = 1 ORDER BY u.display_name COLLATE NOCASE",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(ChatUserOption { id: row.get(0)?, full_name: row.get(1)?, role: row.get(2)?, role_label: row.get(3)? })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
