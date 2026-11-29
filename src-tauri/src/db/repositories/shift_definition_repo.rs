use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::shift::{CreateShiftDefinition, ShiftDefinition, UpdateShiftDefinition};

const COLUMNS: &str = "id, code, label, active, sort_order";

fn map_row(row: &Row<'_>) -> rusqlite::Result<ShiftDefinition> {
    Ok(ShiftDefinition {
        id: row.get(0)?,
        code: row.get(1)?,
        label: row.get(2)?,
        active: row.get::<_, i64>(3)? == 1,
        sort_order: row.get(4)?,
    })
}

pub fn all(connection: &Connection, active_only: bool) -> Result<Vec<ShiftDefinition>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM shift_definitions \
         WHERE (?1 = 0 OR active = 1) ORDER BY sort_order, id"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![active_only], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn active_count(connection: &Connection) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM shift_definitions WHERE active = 1",
        [],
        |row| row.get(0),
    )?)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<ShiftDefinition>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM shift_definitions WHERE id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_row)
        .optional()?)
}

pub fn find_by_code(
    connection: &Connection,
    code: &str,
) -> Result<Option<ShiftDefinition>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM shift_definitions WHERE code = ?1");
    Ok(connection
        .query_row(&sql, params![code], map_row)
        .optional()?)
}

pub fn is_active(connection: &Connection, code: &str) -> Result<bool, AppError> {
    Ok(connection
        .query_row(
            "SELECT active FROM shift_definitions WHERE code = ?1",
            params![code],
            |row| row.get::<_, i64>(0),
        )
        .optional()?
        == Some(1))
}

pub fn create(
    connection: &Connection,
    input: &CreateShiftDefinition,
) -> Result<ShiftDefinition, AppError> {
    match connection.execute(
        "INSERT INTO shift_definitions (code, label, active, sort_order) \
         VALUES (?1, ?2, 1, ?3)",
        params![input.code, input.label, input.sort_order],
    ) {
        Ok(_) => {}
        Err(rusqlite::Error::SqliteFailure(ref detail, _))
            if detail.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            return Err(AppError::Domain {
                code: "SHIFT_DEFINITION_EXISTS",
                message: format!("Shift code '{}' already exists", input.code),
            });
        }
        Err(error) => return Err(error.into()),
    }
    find_by_id(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created shift definition".into()))
}

pub fn update(
    connection: &Connection,
    id: i64,
    input: &UpdateShiftDefinition,
) -> Result<ShiftDefinition, AppError> {
    connection.execute(
        "UPDATE shift_definitions SET label = ?2, active = ?3, sort_order = ?4, \
         updated_at = datetime('now') WHERE id = ?1",
        params![id, input.label, input.active, input.sort_order],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("shift definition {id}")))
}

pub fn usage_count(connection: &Connection, code: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM shifts WHERE shift_type = ?1",
        params![code],
        |row| row.get(0),
    )?)
}

pub fn delete(connection: &Connection, id: i64) -> Result<bool, AppError> {
    Ok(connection.execute("DELETE FROM shift_definitions WHERE id = ?1", params![id])? > 0)
}
