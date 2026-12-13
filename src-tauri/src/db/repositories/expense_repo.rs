use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::expense::{CreateExpense, Expense, ExpenseFilter};

/// Shared with `report_repo`. The last column is the attributed person's name.
pub(crate) const COLUMNS: &str = "id, shift_id, category, description, amount_paise, spent_on, created_at,      attributed_to_type, attributed_to_id, expense_kind,      CASE attributed_to_type WHEN 'staff' THEN (SELECT s.name FROM staff s WHERE s.id = expenses.attributed_to_id)        WHEN 'doctor' THEN (SELECT d.name FROM doctors d WHERE d.id = expenses.attributed_to_id) END";

pub(crate) fn map_row(row: &Row<'_>) -> rusqlite::Result<Expense> {
    Ok(Expense {
        id: row.get(0)?,
        shift_id: row.get(1)?,
        category: row.get(2)?,
        description: row.get(3)?,
        amount_paise: row.get(4)?,
        spent_on: row.get(5)?,
        created_at: row.get(6)?,
        attributed_to_type: row.get(7)?,
        attributed_to_id: row.get(8)?,
        expense_kind: row.get(9)?,
        attributed_to_name: row.get(10)?,
    })
}

pub fn by_date(connection: &Connection, date: &str) -> Result<Vec<Expense>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM expenses WHERE spent_on = ?1 ORDER BY id");
    let mut statement = connection.prepare(&sql)?;
    let expenses = statement.query_map(params![date], map_row)?;
    Ok(expenses.collect::<Result<Vec<_>, _>>()?)
}

pub fn create(connection: &Connection, input: &CreateExpense) -> Result<Expense, AppError> {
    connection.execute(
        "INSERT INTO expenses (shift_id, category, description, amount_paise, spent_on, attributed_to_type, attributed_to_id, expense_kind) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            input.shift_id,
            input.category,
            input.description,
            input.amount_paise,
            input.spent_on,
            input.attributed_to_type,
            input.attributed_to_id,
            input.expense_kind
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

/// Expenses matching every filter that is set (NULL parameters match all).
pub fn list_filtered(connection: &Connection, filter: &ExpenseFilter) -> Result<Vec<Expense>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM expenses          WHERE (?1 IS NULL OR attributed_to_type = ?1)            AND (?2 IS NULL OR attributed_to_id = ?2)            AND (?3 IS NULL OR expense_kind = ?3)            AND (?4 IS NULL OR spent_on >= ?4)            AND (?5 IS NULL OR spent_on <= ?5)          ORDER BY spent_on DESC, id DESC"
    );
    let mut statement = connection.prepare(&sql)?;
    let expenses = statement.query_map(
        params![
            filter.attributed_to_type,
            filter.attributed_to_id,
            filter.expense_kind,
            filter.start_date,
            filter.end_date
        ],
        map_row,
    )?;
    Ok(expenses.collect::<Result<Vec<_>, _>>()?)
}
