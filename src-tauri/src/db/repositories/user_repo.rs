use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::user::{CreateUser, Role, UpdateUser, User};

const COLUMNS: &str =
    "id, username, display_name AS full_name, password_hash, role, staff_id, doctor_id, \
     active, must_change_password, created_at, last_login_at";

fn map_role(value: &str) -> Role {
    Role::parse(value).unwrap_or(Role::Reception)
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<User> {
    Ok(User {
        id: row.get(0)?,
        username: row.get(1)?,
        full_name: row.get(2)?,
        password_hash: row.get(3)?,
        role: map_role(&row.get::<_, String>(4)?),
        staff_id: row.get(5)?,
        doctor_id: row.get(6)?,
        active: row.get::<_, i64>(7)? != 0,
        must_change_password: row.get::<_, i64>(8)? != 0,
        created_at: row.get(9)?,
        last_login_at: row.get(10)?,
    })
}

pub fn count(connection: &Connection) -> Result<i64, AppError> {
    Ok(connection.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0))?)
}

pub fn list(connection: &Connection) -> Result<Vec<User>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM users ORDER BY username ASC");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<User>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM users WHERE id = ?1");
    Ok(connection.query_row(&sql, params![id], map_row).optional()?)
}

pub fn find_by_username(connection: &Connection, username: &str) -> Result<Option<User>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM users WHERE username = ?1 COLLATE NOCASE");
    Ok(connection.query_row(&sql, params![username], map_row).optional()?)
}

pub fn create(
    connection: &Connection,
    input: &CreateUser,
    password_hash: &str,
) -> Result<User, AppError> {
    connection.execute(
        "INSERT INTO users \
         (username, display_name, password_hash, role, staff_id, doctor_id) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            input.username.trim(),
            input.full_name.trim(),
            password_hash,
            input.role.as_str(),
            input.staff_id,
            input.doctor_id,
        ],
    )?;
    find_by_id(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created user".into()))
}

pub fn update(connection: &Connection, id: i64, input: &UpdateUser) -> Result<User, AppError> {
    connection.execute(
        "UPDATE users SET display_name = ?2, role = ?3, active = ?4, \
         staff_id = ?5, doctor_id = ?6 WHERE id = ?1",
        params![
            id,
            input.full_name.trim(),
            input.role.as_str(),
            i64::from(input.active),
            input.staff_id,
            input.doctor_id,
        ],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("user {id}")))
}

pub fn set_password(
    connection: &Connection,
    id: i64,
    password_hash: &str,
    must_change_password: bool,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE users SET password_hash = ?2, must_change_password = ?3 WHERE id = ?1",
        params![id, password_hash, i64::from(must_change_password)],
    )?;
    Ok(())
}

pub fn touch_login(connection: &Connection, id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE users SET last_login_at = datetime('now') WHERE id = ?1",
        params![id],
    )?;
    Ok(())
}
