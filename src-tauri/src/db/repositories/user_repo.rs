use std::collections::HashMap;

use rusqlite::{params, types::Type, Connection, OptionalExtension, Row};

use crate::db::repositories::role_repo;
use crate::errors::AppError;
use crate::models::user::{CreateUser, Role, UpdateUser, User};

const COLUMNS: &str = "u.id, u.username, u.display_name AS full_name, u.password_hash, r.profile, \
     u.role AS role_code, r.label AS role_label, u.staff_id, u.doctor_id, \
     u.active, r.active AS role_active, u.must_change_password, \
     u.created_at, u.last_login_at";

const FROM: &str = "FROM users u JOIN roles r ON r.code = u.role";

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

struct UserRow {
    id: i64,
    username: String,
    full_name: String,
    password_hash: String,
    profile: Role,
    role_code: String,
    role_label: String,
    staff_id: Option<i64>,
    doctor_id: Option<i64>,
    active: bool,
    role_active: bool,
    must_change_password: bool,
    created_at: String,
    last_login_at: Option<String>,
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<UserRow> {
    let profile: String = row.get(4)?;
    Ok(UserRow {
        id: row.get(0)?,
        username: row.get(1)?,
        full_name: row.get(2)?,
        password_hash: row.get(3)?,
        profile: Role::parse(&profile).ok_or_else(|| invalid(4, &profile))?,
        role_code: row.get(5)?,
        role_label: row.get(6)?,
        staff_id: row.get(7)?,
        doctor_id: row.get(8)?,
        active: row.get::<_, i64>(9)? != 0,
        role_active: row.get::<_, i64>(10)? != 0,
        must_change_password: row.get::<_, i64>(11)? != 0,
        created_at: row.get(12)?,
        last_login_at: row.get(13)?,
    })
}

fn hydrate(connection: &Connection, row: UserRow) -> Result<User, AppError> {
    Ok(User {
        id: row.id,
        username: row.username,
        full_name: row.full_name,
        password_hash: row.password_hash,
        role: row.profile,
        role_code: row.role_code.clone(),
        role_label: row.role_label,
        permissions: role_repo::permissions(connection, &row.role_code)?,
        staff_id: row.staff_id,
        doctor_id: row.doctor_id,
        active: row.active && row.role_active,
        must_change_password: row.must_change_password,
        created_at: row.created_at,
        last_login_at: row.last_login_at,
    })
}

pub fn count(connection: &Connection) -> Result<i64, AppError> {
    Ok(connection.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0))?)
}

pub fn list(connection: &Connection) -> Result<Vec<User>, AppError> {
    let mut roles = HashMap::new();
    for role in role_repo::list(connection)? {
        roles.insert(
            role.code.clone(),
            role_repo::permissions(connection, &role.code)?,
        );
    }
    let sql = format!("SELECT {COLUMNS} {FROM} ORDER BY u.username ASC");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    rows.map(|row| {
        let row = row?;
        Ok(User {
            id: row.id,
            username: row.username,
            full_name: row.full_name,
            password_hash: row.password_hash,
            role: row.profile,
            role_code: row.role_code.clone(),
            role_label: row.role_label,
            permissions: roles.get(&row.role_code).cloned().unwrap_or_default(),
            staff_id: row.staff_id,
            doctor_id: row.doctor_id,
            active: row.active && row.role_active,
            must_change_password: row.must_change_password,
            created_at: row.created_at,
            last_login_at: row.last_login_at,
        })
    })
    .collect()
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<User>, AppError> {
    let sql = format!("SELECT {COLUMNS} {FROM} WHERE u.id = ?1");
    let row = connection
        .query_row(&sql, params![id], map_row)
        .optional()?;
    row.map(|row| hydrate(connection, row)).transpose()
}

pub fn find_by_username(connection: &Connection, username: &str) -> Result<Option<User>, AppError> {
    let sql = format!("SELECT {COLUMNS} {FROM} WHERE u.username = ?1 COLLATE NOCASE");
    let row = connection
        .query_row(&sql, params![username], map_row)
        .optional()?;
    row.map(|row| hydrate(connection, row)).transpose()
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
            input.role_code,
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
            input.role_code,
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
