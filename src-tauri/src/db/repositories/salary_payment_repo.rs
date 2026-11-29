use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::salary_payment::{CreateSalaryPayment, SalaryPayment};

const COLUMNS: &str =
    "p.id, p.staff_id, s.name, p.month, p.amount_paise, p.paid_on, p.payment_method, p.notes, p.created_at";

fn map_row(row: &Row<'_>) -> rusqlite::Result<SalaryPayment> {
    Ok(SalaryPayment {
        id: row.get(0)?,
        staff_id: row.get(1)?,
        staff_name: row.get(2)?,
        month: row.get(3)?,
        amount_paise: row.get(4)?,
        paid_on: row.get(5)?,
        payment_method: row.get(6)?,
        notes: row.get(7)?,
        created_at: row.get(8)?,
    })
}

pub fn by_month(connection: &Connection, month: &str) -> Result<Vec<SalaryPayment>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM salary_payments p \
         JOIN staff s ON s.id = p.staff_id \
         WHERE p.month = ?1 ORDER BY s.name COLLATE NOCASE"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![month], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn by_staff_and_month(
    connection: &Connection,
    staff_id: i64,
    month: &str,
) -> Result<Option<SalaryPayment>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM salary_payments p \
         JOIN staff s ON s.id = p.staff_id \
         WHERE p.staff_id = ?1 AND p.month = ?2"
    );
    Ok(connection
        .query_row(&sql, params![staff_id, month], map_row)
        .optional()?)
}

pub fn by_paid_on(connection: &Connection, date: &str) -> Result<Vec<SalaryPayment>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM salary_payments p \
         JOIN staff s ON s.id = p.staff_id \
         WHERE p.paid_on = ?1 ORDER BY s.name COLLATE NOCASE"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![date], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn exists(connection: &Connection, staff_id: i64, month: &str) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM salary_payments WHERE staff_id = ?1 AND month = ?2)",
        params![staff_id, month],
        |row| row.get::<_, i64>(0).map(|value| value != 0),
    )?)
}

pub fn create(
    connection: &Connection,
    input: &CreateSalaryPayment,
) -> Result<SalaryPayment, AppError> {
    connection.execute(
        "INSERT INTO salary_payments (staff_id, month, amount_paise, paid_on, payment_method, notes) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            input.staff_id,
            input.month,
            input.amount_paise,
            input.paid_on,
            input.payment_method,
            input.notes
        ],
    )?;
    by_staff_and_month(connection, input.staff_id, &input.month)?
        .ok_or_else(|| AppError::NotFound("created salary payment".into()))
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<SalaryPayment>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM salary_payments p \
         JOIN staff s ON s.id = p.staff_id \
         WHERE p.id = ?1"
    );
    Ok(connection
        .query_row(&sql, params![id], map_row)
        .optional()?)
}

pub fn delete(connection: &Connection, id: i64) -> Result<bool, AppError> {
    let deleted = connection.execute("DELETE FROM salary_payments WHERE id = ?1", params![id])?;
    Ok(deleted > 0)
}
