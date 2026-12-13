use std::path::Path;

use crate::db::{self, repositories::{daily_record_repo, expense_repo, shift_repo}};
use crate::errors::AppError;
use crate::models::expense::{CreateExpense, Expense, ExpenseFilter};
use crate::services::audit_service;

mod attribution;
pub use attribution::ExpensePerson;


const CATEGORIES: [&str; 5] = ["salary", "utilities", "supplies", "maintenance", "other"];

#[cfg(test)]
pub fn list(db_path: &Path) -> Result<Vec<Expense>, AppError> {
    list_filtered(db_path, ExpenseFilter::default())
}

pub fn create(db_path: &Path, mut input: CreateExpense, actor: &str) -> Result<Expense, AppError> {
    validate(&input)?;
    let mut connection = db::open(db_path)?;
    crate::services::shift_service::require_active_session_named(&connection, actor)?;
    attribution::check(&connection, &mut input)?;
    if let Some(shift_id) = input.shift_id {
        if shift_id <= 0 {
            return Err(AppError::Validation("shiftId must be positive".into()));
        }
        if !shift_repo::is_open(&connection, shift_id)? {
            return Err(AppError::Domain {
                code: "SHIFT_CLOSED",
                message: "Expenses can only be linked to an open shift".into(),
            });
        }
    }
    daily_record_repo::assert_not_finalized(&connection, &input.spent_on)?;
    let transaction = connection.transaction()?;
    let expense = expense_repo::create(&transaction, &input)?;
    audit_service::record_in(
        &transaction,
        "expense.create",
        "expense",
        Some(&expense.id.to_string()),
        &format!(
            "{} expense of {} paisa on {}: {}",
            input.category, input.amount_paise, input.spent_on, input.description
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(expense)
}

pub fn delete(db_path: &Path, id: i64, actor: &str) -> Result<bool, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let mut connection = db::open(db_path)?;
    let expense = expense_repo::find_by_id(&connection, id)?;
    if let Some(expense) = &expense {
        daily_record_repo::assert_not_finalized(&connection, &expense.spent_on)?;
    }
    let transaction = connection.transaction()?;
    let deleted = expense_repo::delete(&transaction, id)?;
    if let Some(expense) = expense {
        audit_service::record_in(
            &transaction,
            "expense.delete",
            "expense",
            Some(&id.to_string()),
            &format!(
                "Deleted {} expense of {} paisa on {}",
                expense.category, expense.amount_paise, expense.spent_on
            ),
            Some(actor),
        )?;
    }
    transaction.commit()?;
    Ok(deleted)
}

/// Expenses filtered by person, kind and date range (any filter may be blank).
pub fn list_people(db_path: &Path) -> Result<Vec<ExpensePerson>, AppError> {
    attribution::people(&db::open(db_path)?)
}

pub fn list_filtered(db_path: &Path, filter: ExpenseFilter) -> Result<Vec<Expense>, AppError> {
    let filter = attribution::clean_filter(filter)?;
    expense_repo::list_filtered(&db::open(db_path)?, &filter)
}

fn validate(input: &CreateExpense) -> Result<(), AppError> {
    if !CATEGORIES.contains(&input.category.as_str()) {
        return Err(AppError::Validation("unknown expense category".into()));
    }
    if input.description.trim().is_empty() || input.description.len() > 200 {
        return Err(AppError::Validation(
            "description must be 1-200 characters".into(),
        ));
    }
    if input.amount_paise < 0 {
        return Err(AppError::Validation("amount cannot be negative".into()));
    }
    if !is_iso_date(&input.spent_on) {
        return Err(AppError::Validation("spentOn must be YYYY-MM-DD".into()));
    }
    Ok(())
}

pub(crate) fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if ![
        0, 1, 2, 3, 5, 6, 8, 9,
    ]
        .iter()
        .all(|&index| bytes[index].is_ascii_digit())
    {
        return false;
    }
    let month = value[5..7].parse::<u32>().unwrap_or(0);
    let day = value[8..10].parse::<u32>().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

#[cfg(test)]
mod tests;
