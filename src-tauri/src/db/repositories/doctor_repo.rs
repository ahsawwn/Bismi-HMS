use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::doctor::{CreateDoctor, Doctor, UpdateDoctor};

const COLUMNS: &str =
    "id, name, specialty, default_fee_paise, active, on_duty, created_at, pmdc_number, specialty_detail, home_visit_enabled";

fn map_row(row: &Row<'_>) -> rusqlite::Result<Doctor> {
    Ok(Doctor {
        id: row.get(0)?,
        name: row.get(1)?,
        specialty: row.get(2)?,
        default_fee_paise: row.get(3)?,
        active: row.get::<_, i64>(4)? != 0,
        on_duty: row.get::<_, i64>(5)? != 0,
        created_at: row.get(6)?,
        pmdc_number: row.get(7)?,
        specialty_detail: row.get(8)?,
        home_visit_enabled: row.get::<_, i64>(9)? != 0,
    })
}

pub fn list(connection: &Connection) -> Result<Vec<Doctor>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM doctors ORDER BY active DESC, on_duty DESC, name ASC");
    let mut statement = connection.prepare(&sql)?;
    let doctors = statement.query_map([], map_row)?;
    Ok(doctors.collect::<Result<Vec<_>, _>>()?)
}

/// Only active doctors who explicitly toggled themselves on duty are assignable.
pub fn list_on_duty(connection: &Connection) -> Result<Vec<Doctor>, AppError> {
    let sql =
        format!("SELECT {COLUMNS} FROM doctors WHERE active = 1 AND on_duty = 1 ORDER BY name ASC");
    let mut statement = connection.prepare(&sql)?;
    let doctors = statement.query_map([], map_row)?;
    Ok(doctors.collect::<Result<Vec<_>, _>>()?)
}

pub fn set_duty(connection: &Connection, id: i64, on_duty: bool) -> Result<Doctor, AppError> {
    connection.execute(
        "UPDATE doctors SET on_duty = ?2 WHERE id = ?1",
        params![id, i64::from(on_duty)],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("doctor {id}")))
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<Doctor>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM doctors WHERE id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_row)
        .optional()?)
}

pub fn create(connection: &Connection, input: &CreateDoctor) -> Result<Doctor, AppError> {
    connection.execute(
        "INSERT INTO doctors (name, specialty, default_fee_paise, specialty_detail) VALUES (?1, ?2, ?3, ?4)",
        params![input.name, input.specialty, input.default_fee_paise, input.specialty_detail],
    )?;
    find_by_id(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created doctor".into()))
}

pub fn update(connection: &Connection, id: i64, input: &UpdateDoctor) -> Result<Doctor, AppError> {
    connection.execute(
        "UPDATE doctors SET name = ?2, specialty = ?3, default_fee_paise = ?4, active = ?5, \
         pmdc_number = ?6, specialty_detail = ?7 WHERE id = ?1",
        params![
            id,
            input.name,
            input.specialty,
            input.default_fee_paise,
            i64::from(input.active),
            input.pmdc_number,
            input.specialty_detail,
        ],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("doctor {id}")))
}

pub fn deactivate(connection: &Connection, id: i64) -> Result<Doctor, AppError> {
    connection.execute(
        "UPDATE doctors SET active = 0, on_duty = 0 WHERE id = ?1",
        params![id],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("doctor {id}")))
}
