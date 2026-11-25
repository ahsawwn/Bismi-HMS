use std::path::Path;

use crate::db::{self, repositories::expense_repo};
use crate::errors::AppError;
use crate::models::expense::{CreateExpense, Expense};

const CATEGORIES: [&str; 5] = ["salary", "utilities", "supplies", "maintenance", "other"];

pub fn list(db_path: &Path) -> Result<Vec<Expense>, AppError> {
    let connection = db::open(db_path)?;
    expense_repo::list(&connection)
}

pub fn create(db_path: &Path, input: CreateExpense) -> Result<Expense, AppError> {
    validate(&input)?;
    let connection = db::open(db_path)?;
    expense_repo::create(&connection, &input)
}

pub fn delete(db_path: &Path, id: i64) -> Result<bool, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let connection = db::open(db_path)?;
    expense_repo::delete(&connection, id)
}

fn validate(input: &CreateExpense) -> Result<(), AppError> {
    if !CATEGORIES.contains(&input.category.as_str()) {
        return Err(AppError::Validation("unknown expense category".into()));
    }
    if input.description.trim().is_empty() || input.description.len() > 200 {
        return Err(AppError::Validation("description must be 1-200 characters".into()));
    }
    if input.amount_paise < 0 {
        return Err(AppError::Validation("amount cannot be negative".into()));
    }
    if !is_iso_date(&input.spent_on) {
        return Err(AppError::Validation("spentOn must be YYYY-MM-DD".into()));
    }
    Ok(())
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if ![0, 1, 2, 3, 5, 6, 8, 9]
        .iter()
        .all(|&index| bytes[index].is_ascii_digit())
    {
        return false;
    }
    let month = value[5..7].parse::<u32>().unwrap_or(0);
    let day = value[8..10].parse::<u32>().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}
