use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::income::{CreateIncome, Income};

const COLUMNS: &str =
    "id, source, description, amount_paise, payment_method, received_on, created_at";

fn map_row(row: &Row<'_>) -> rusqlite::Result<Income> {
    Ok(Income {
        id: row.get(0)?,
        source: row.get(1)?,
        description: row.get(2)?,
        amount_paise: row.get(3)?,
        payment_method: row.get(4)?,
        received_on: row.get(5)?,
        created_at: row.get(6)?,
    })
}

pub fn list(connection: &Connection) -> Result<Vec<Income>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM incomes ORDER BY received_on DESC, id DESC");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn create(connection: &Connection, input: &CreateIncome) -> Result<Income, AppError> {
    connection.execute(
        "INSERT INTO incomes (source, description, amount_paise, payment_method, received_on) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            input.source,
            input.description,
            input.amount_paise,
            input.payment_method,
            input.received_on
        ],
    )?;
    find_by_id(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created income".into()))
}

pub fn delete(connection: &Connection, id: i64) -> Result<bool, AppError> {
    let deleted = connection.execute("DELETE FROM incomes WHERE id = ?1", params![id])?;
    Ok(deleted > 0)
}

pub fn by_date(connection: &Connection, date: &str) -> Result<Vec<Income>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM incomes WHERE received_on = ?1 ORDER BY id");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![date], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[allow(dead_code)] // Reserved for future income-by-source reporting.
pub fn by_source(
    connection: &Connection,
    start: &str,
    end: &str,
) -> Result<Vec<(String, i64)>, AppError> {
    let mut statement = connection.prepare(
        "SELECT source, COALESCE(SUM(amount_paise), 0) FROM incomes \
         WHERE received_on BETWEEN ?1 AND ?2 GROUP BY source ORDER BY SUM(amount_paise) DESC",
    )?;
    let rows = statement.query_map(params![start, end], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<Income>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM incomes WHERE id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_row)
        .optional()?)
}
