use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::permission::{Permission, UserGrant};

pub mod audit;

/// One query: a user grant or the profile's default. Admin is decided in code.
pub fn has(connection: &Connection, user_id: i64, profile: &str, name: &str) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM permissions p WHERE p.name = ?1 AND (
           EXISTS(SELECT 1 FROM user_permissions up WHERE up.user_id = ?2 AND up.permission_id = p.id)
           OR EXISTS(SELECT 1 FROM role_default_permissions rp WHERE rp.role = ?3 AND rp.permission_id = p.id)))",
        params![name, user_id, profile],
        |row| row.get(0),
    )?)
}

fn map_permission(row: &Row<'_>) -> rusqlite::Result<Permission> {
    Ok(Permission {
        id: row.get(0)?,
        name: row.get(1)?,
        display_name: row.get(2)?,
        description: row.get(3)?,
        category: row.get(4)?,
        sensitive: row.get::<_, i64>(5)? != 0,
    })
}

pub fn list(connection: &Connection) -> Result<Vec<Permission>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, name, display_name, description, category, sensitive FROM permissions ORDER BY id",
    )?;
    let rows = statement.query_map([], map_permission)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn find(connection: &Connection, name: &str) -> Result<Option<Permission>, AppError> {
    Ok(connection
        .query_row(
            "SELECT id, name, display_name, description, category, sensitive FROM permissions WHERE name = ?1",
            [name],
            map_permission,
        )
        .optional()?)
}

pub fn role_defaults(connection: &Connection, profile: &str) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT p.name FROM role_default_permissions rp JOIN permissions p ON p.id = rp.permission_id
         WHERE rp.role = ?1 ORDER BY p.id",
    )?;
    let rows = statement.query_map([profile], |row| row.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn user_grants(connection: &Connection, user_id: i64) -> Result<Vec<UserGrant>, AppError> {
    let mut statement = connection.prepare(
        "SELECT p.name, p.display_name, p.category, g.username, up.granted_at, up.notes
         FROM user_permissions up JOIN permissions p ON p.id = up.permission_id
         LEFT JOIN users g ON g.id = up.granted_by
         WHERE up.user_id = ?1 ORDER BY p.id",
    )?;
    let rows = statement.query_map([user_id], |row| {
        Ok(UserGrant {
            permission: row.get(0)?,
            display_name: row.get(1)?,
            category: row.get(2)?,
            granted_by: row.get(3)?,
            granted_at: row.get(4)?,
            notes: row.get(5)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// `true` when a row was added (false: the user already had the grant).
pub fn insert_grant(
    connection: &Connection,
    user_id: i64,
    permission_id: i64,
    actor_id: i64,
    notes: Option<&str>,
) -> Result<bool, AppError> {
    Ok(connection.execute(
        "INSERT OR IGNORE INTO user_permissions (user_id, permission_id, granted_by, notes)
         VALUES (?1, ?2, ?3, ?4)",
        params![user_id, permission_id, actor_id, notes],
    )? == 1)
}

pub fn delete_grant(connection: &Connection, user_id: i64, permission_id: i64) -> Result<bool, AppError> {
    Ok(connection.execute(
        "DELETE FROM user_permissions WHERE user_id = ?1 AND permission_id = ?2",
        params![user_id, permission_id],
    )? == 1)
}

pub fn insert_role_default(connection: &Connection, profile: &str, permission_id: i64) -> Result<bool, AppError> {
    Ok(connection.execute(
        "INSERT OR IGNORE INTO role_default_permissions (role, permission_id) VALUES (?1, ?2)",
        params![profile, permission_id],
    )? == 1)
}

pub fn delete_role_default(connection: &Connection, profile: &str, permission_id: i64) -> Result<bool, AppError> {
    Ok(connection.execute(
        "DELETE FROM role_default_permissions WHERE role = ?1 AND permission_id = ?2",
        params![profile, permission_id],
    )? == 1)
}

/// The role profile of a login (`users.role` is the role code).
pub fn user_profile(connection: &Connection, user_id: i64) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT r.profile FROM users u JOIN roles r ON r.code = u.role WHERE u.id = ?1",
            [user_id],
            |row| row.get(0),
        )
        .optional()?)
}
