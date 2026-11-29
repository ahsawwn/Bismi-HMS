use rusqlite::{params, types::Type, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::role::{Capability, CreateRole, RoleDefinition, RoleProfile, UpdateRole};

#[derive(Debug, Clone)]
pub struct RoleRow {
    pub code: String,
    pub label: String,
    pub profile: RoleProfile,
    pub active: bool,
    pub system: bool,
    pub sort_order: i64,
}

fn invalid(column: usize, value: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        column,
        Type::Text,
        Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("unknown stored value '{value}'"),
        )),
    )
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<RoleRow> {
    let profile: String = row.get(2)?;
    Ok(RoleRow {
        code: row.get(0)?,
        label: row.get(1)?,
        profile: RoleProfile::parse(&profile).ok_or_else(|| invalid(2, &profile))?,
        active: row.get::<_, i64>(3)? != 0,
        system: row.get::<_, i64>(4)? != 0,
        sort_order: row.get(5)?,
    })
}

pub fn list(connection: &Connection) -> Result<Vec<RoleRow>, AppError> {
    let mut statement = connection.prepare(
        "SELECT code, label, profile, active, system, sort_order FROM roles \
         ORDER BY sort_order ASC, code ASC",
    )?;
    let rows = statement.query_map([], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find(connection: &Connection, code: &str) -> Result<Option<RoleRow>, AppError> {
    Ok(connection
        .query_row(
            "SELECT code, label, profile, active, system, sort_order FROM roles WHERE code = ?1",
            params![code],
            map_row,
        )
        .optional()?)
}

pub fn permissions(connection: &Connection, code: &str) -> Result<Vec<Capability>, AppError> {
    let mut statement = connection.prepare(
        "SELECT permission FROM role_permissions WHERE role_code = ?1 ORDER BY permission ASC",
    )?;
    let rows = statement.query_map(params![code], |row| {
        let value: String = row.get(0)?;
        Capability::parse(&value).ok_or_else(|| invalid(0, &value))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn assemble(row: RoleRow, permissions: Vec<Capability>) -> RoleDefinition {
    RoleDefinition {
        code: row.code,
        label: row.label,
        profile: row.profile,
        active: row.active,
        system: row.system,
        sort_order: row.sort_order,
        permissions,
    }
}

pub fn get(connection: &Connection, code: &str) -> Result<Option<RoleDefinition>, AppError> {
    let Some(row) = find(connection, code)? else {
        return Ok(None);
    };
    Ok(Some(assemble(row, permissions(connection, code)?)))
}

pub fn create(connection: &Connection, input: &CreateRole) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO roles (code, label, profile, active, system, sort_order) \
         VALUES (?1, ?2, ?3, 1, 0, ?4)",
        params![
            input.code.trim(),
            input.label.trim(),
            input.profile.as_str(),
            input.sort_order,
        ],
    )?;
    replace_permissions(connection, &input.code, &input.permissions)
}

pub fn update(connection: &Connection, code: &str, input: &UpdateRole) -> Result<(), AppError> {
    connection.execute(
        "UPDATE roles SET label = ?2, active = ?3, sort_order = ?4 WHERE code = ?1",
        params![
            code,
            input.label.trim(),
            i64::from(input.active),
            input.sort_order
        ],
    )?;
    replace_permissions(connection, code, &input.permissions)
}

pub fn replace_permissions(
    connection: &Connection,
    code: &str,
    permissions: &[Capability],
) -> Result<(), AppError> {
    connection.execute(
        "DELETE FROM role_permissions WHERE role_code = ?1",
        params![code],
    )?;
    let mut statement = connection
        .prepare("INSERT INTO role_permissions (role_code, permission) VALUES (?1, ?2)")?;
    for capability in permissions {
        statement.execute(params![code, capability.as_str()])?;
    }
    Ok(())
}

pub fn count_active_users(connection: &Connection, code: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM users WHERE role = ?1 AND active = 1",
        params![code],
        |row| row.get(0),
    )?)
}
