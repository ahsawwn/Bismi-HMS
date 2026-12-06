use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::staff::{CreateStaff, Staff, UpdateStaff};

const COLUMNS: &str =
    "id, name, role, phone, monthly_salary_paise, joined_on, active, notes, created_at, assigned_ward_id";

fn map_row(row: &Row<'_>) -> rusqlite::Result<Staff> {
    Ok(Staff {
        id: row.get(0)?,
        name: row.get(1)?,
        role: row.get(2)?,
        phone: row.get(3)?,
        monthly_salary_paise: row.get(4)?,
        joined_on: row.get(5)?,
        active: row.get::<_, i64>(6)? != 0,
        notes: row.get(7)?,
        created_at: row.get(8)?,
        assigned_ward_id: row.get(9)?,
    })
}

pub fn list(connection: &Connection) -> Result<Vec<Staff>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM staff ORDER BY active DESC, name COLLATE NOCASE");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[allow(dead_code)] // Used by service tests and kept for active-staff filters.
pub fn active(connection: &Connection) -> Result<Vec<Staff>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM staff WHERE active = 1 ORDER BY name COLLATE NOCASE");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<Staff>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM staff WHERE id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_row)
        .optional()?)
}

pub fn create(connection: &Connection, input: &CreateStaff) -> Result<Staff, AppError> {
    connection.execute(
        "INSERT INTO staff (name, role, phone, monthly_salary_paise, joined_on, notes, assigned_ward_id) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            input.name,
            input.role,
            input.phone,
            input.monthly_salary_paise,
            input.joined_on,
            input.notes,
            input.assigned_ward_id
        ],
    )?;
    find_by_id(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created staff member".into()))
}

pub fn update(connection: &Connection, id: i64, input: &UpdateStaff) -> Result<Staff, AppError> {
    connection.execute(
        "UPDATE staff SET name = ?2, role = ?3, phone = ?4, monthly_salary_paise = ?5, \
         joined_on = ?6, active = ?7, notes = ?8, assigned_ward_id = ?9 WHERE id = ?1",
        params![
            id,
            input.name,
            input.role,
            input.phone,
            input.monthly_salary_paise,
            input.joined_on,
            i64::from(input.active),
            input.notes,
            input.assigned_ward_id
        ],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("staff {id}")))
}

pub fn set_active(connection: &Connection, id: i64, active: bool) -> Result<Staff, AppError> {
    connection.execute(
        "UPDATE staff SET active = ?2 WHERE id = ?1",
        params![id, i64::from(active)],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("staff {id}")))
}
