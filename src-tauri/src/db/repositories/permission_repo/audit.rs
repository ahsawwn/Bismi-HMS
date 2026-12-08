use rusqlite::{params, Connection};

use crate::errors::AppError;
use crate::models::permission::{PermissionAuditEntry, PermissionAuditFilter};

/// Exactly one of `user_id` / `role` is set (a CHECK enforces it).
pub fn insert(
    connection: &Connection,
    user_id: Option<i64>,
    role: Option<&str>,
    permission_id: i64,
    action: &str,
    actor_id: i64,
    notes: Option<&str>,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO permission_audit (user_id, role, permission_id, action, actor_id, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![user_id, role, permission_id, action, actor_id, notes],
    )?;
    Ok(())
}

/// Newest first, at most 500 rows.
pub fn list(connection: &Connection, filter: &PermissionAuditFilter) -> Result<Vec<PermissionAuditEntry>, AppError> {
    let mut statement = connection.prepare(
        "SELECT a.id, a.user_id, u.display_name, a.role, p.name, p.display_name, a.action,
                actor.display_name, a.notes, a.created_at
         FROM permission_audit a
         JOIN permissions p ON p.id = a.permission_id
         JOIN users actor ON actor.id = a.actor_id
         LEFT JOIN users u ON u.id = a.user_id
         WHERE (?1 IS NULL OR a.user_id = ?1)
           AND (?2 IS NULL OR p.name = ?2)
           AND (?3 IS NULL OR date(a.created_at) >= ?3)
           AND (?4 IS NULL OR date(a.created_at) <= ?4)
         ORDER BY a.created_at DESC, a.id DESC LIMIT 500",
    )?;
    let rows = statement.query_map(
        params![filter.user_id, filter.permission, filter.date_from, filter.date_to],
        |row| {
            Ok(PermissionAuditEntry {
                id: row.get(0)?,
                user_id: row.get(1)?,
                user_name: row.get(2)?,
                role: row.get(3)?,
                permission: row.get(4)?,
                display_name: row.get(5)?,
                action: row.get(6)?,
                actor_name: row.get(7)?,
                notes: row.get(8)?,
                created_at: row.get(9)?,
            })
        },
    )?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
