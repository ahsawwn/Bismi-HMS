use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::expense::{CreateExpense, Expense};

const COLUMNS: &str =
    "id, shift_id, category, description, amount_paise, spent_on, created_at";

fn map_row(row: &Row<'_>) -> rusqlite::Result<Expense> {
    Ok(Expense {
        id: row.get(0)?,
        shift_id: row.get(1)?,
        category: row.get(2)?,
        description: row.get(3)?,
        amount_paise: row.get(4)?,
        spent_on: row.get(5)?,
        created_at: row.get(6)?,
    })
}

pub fn list(connection: &Connection) -> Result<Vec<Expense>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM expenses ORDER BY spent_on DESC, id DESC");
    let mut statement = connection.prepare(&sql)?;
    let expenses = statement.query_map([], map_row)?;
    Ok(expenses.collect::<Result<Vec<_>, _>>()?)
}

pub fn by_date(connection: &Connection, date: &str) -> Result<Vec<Expense>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM expenses WHERE spent_on = ?1 ORDER BY id");
    let mut statement = connection.prepare(&sql)?;
    let expenses = statement.query_map(params![date], map_row)?;
    Ok(expenses.collect::<Result<Vec<_>, _>>()?)
}

pub fn create(connection: &Connection, input: &CreateExpense) -> Result<Expense, AppError> {
    connection.execute(
        "INSERT INTO expenses (shift_id, category, description, amount_paise, spent_on) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            input.shift_id,
            input.category,
            input.description,
            input.amount_paise,
            input.spent_on
        ],
    )?;

    let id = connection.last_insert_rowid();
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("expense {id}")))
}

pub fn delete(connection: &Connection, id: i64) -> Result<bool, AppError> {
    let deleted = connection.execute("DELETE FROM expenses WHERE id = ?1", params![id])?;
    Ok(deleted > 0)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<Expense>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM expenses WHERE id = ?1");
    let expense = connection
        .query_row(&sql, params![id], map_row)
        .optional()?;
    Ok(expense)
}
