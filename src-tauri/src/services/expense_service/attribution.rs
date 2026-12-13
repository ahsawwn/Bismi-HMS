//! Expense attribution (migration 054): an expense may name the staff member or
//! doctor it was paid to or for (advance, reimbursement, bonus, …) and a kind.

use rusqlite::{params, Connection};

use crate::errors::AppError;
use crate::models::expense::{CreateExpense, ExpenseFilter};

pub const EXPENSE_KINDS: [&str; 8] =
    ["general", "salary_advance", "reimbursement", "bonus", "penalty", "loan", "training", "other"];

/// Normalises `none`/blank to no attribution and checks the person exists.
pub fn check(connection: &Connection, input: &mut CreateExpense) -> Result<(), AppError> {
    if !EXPENSE_KINDS.contains(&input.expense_kind.as_str()) {
        return Err(AppError::Validation("unknown expense kind".into()));
    }
    let kind = input.attributed_to_type.as_deref().map(str::trim).unwrap_or("");
    match kind {
        "" | "none" => {
            input.attributed_to_type = None;
            input.attributed_to_id = None;
            Ok(())
        }
        "staff" | "doctor" => {
            let id = input
                .attributed_to_id
                .filter(|id| *id > 0)
                .ok_or_else(|| AppError::Validation(format!("choose the {kind} this expense is for")))?;
            let table = if kind == "staff" { "staff" } else { "doctors" };
            let exists: bool = connection.query_row(
                &format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE id = ?1)"),
                params![id],
                |row| row.get(0),
            )?;
            if !exists {
                return Err(AppError::NotFound(format!("{kind} {id}")));
            }
            input.attributed_to_type = Some(kind.to_string());
            Ok(())
        }
        _ => Err(AppError::Validation("attributedToType must be staff, doctor or none".into())),
    }
}

/// Active staff and doctors an expense can name: id, name and type only (the
/// staff list itself carries salaries and stays admin-only).
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpensePerson {
    pub kind: String,
    pub id: i64,
    pub name: String,
}

pub fn people(connection: &Connection) -> Result<Vec<ExpensePerson>, AppError> {
    let mut statement = connection.prepare(
        "SELECT 'staff', id, name FROM staff WHERE active = 1          UNION ALL SELECT 'doctor', id, name FROM doctors WHERE active = 1 ORDER BY 3 COLLATE NOCASE",
    )?;
    let rows = statement.query_map([], |row| Ok(ExpensePerson { kind: row.get(0)?, id: row.get(1)?, name: row.get(2)? }))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn clean_filter(mut filter: ExpenseFilter) -> Result<ExpenseFilter, AppError> {
    let blank = |value: Option<String>| value.filter(|text| !text.trim().is_empty());
    filter.attributed_to_type = blank(filter.attributed_to_type);
    filter.expense_kind = blank(filter.expense_kind);
    filter.start_date = blank(filter.start_date);
    filter.end_date = blank(filter.end_date);
    if let Some(kind) = filter.expense_kind.as_deref() {
        if !EXPENSE_KINDS.contains(&kind) {
            return Err(AppError::Validation("unknown expense kind".into()));
        }
    }
    for date in [&filter.start_date, &filter.end_date].into_iter().flatten() {
        if !super::is_iso_date(date) {
            return Err(AppError::Validation("dates must be YYYY-MM-DD".into()));
        }
    }
    Ok(filter)
}
