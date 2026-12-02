use std::path::Path;

use crate::db::{
    self,
    repositories::{daily_record_repo, expense_repo, shift_repo},
};
use crate::errors::AppError;
use crate::models::expense::{CreateExpense, Expense};
use crate::services::audit_service;

const CATEGORIES: [&str; 5] = ["salary", "utilities", "supplies", "maintenance", "other"];

pub fn list(db_path: &Path) -> Result<Vec<Expense>, AppError> {
    let connection = db::open(db_path)?;
    expense_repo::list(&connection)
}

pub fn create(db_path: &Path, input: CreateExpense, actor: &str) -> Result<Expense, AppError> {
    validate(&input)?;
    let mut connection = db::open(db_path)?;
    crate::services::shift_service::require_active_session_named(&connection, actor)?;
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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-expense-test-{nanos}.db"))
    }

    fn sample_input() -> CreateExpense {
        CreateExpense {
            shift_id: None,
            category: "utilities".into(),
            description: "Electricity bill".into(),
            amount_paise: 12_550,
            spent_on: "2026-11-26".into(),
        }
    }

    #[test]
    fn create_list_delete_round_trip() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations to run");
        crate::services::shift_service::open_for_test(&path, "accountant");

        let created = create(&path, sample_input(), "accountant").expect("expense to be created");
        assert_eq!(created.amount_paise, 12_550);
        assert_eq!(list(&path).expect("list").len(), 1);

        assert!(delete(&path, created.id, "accountant").expect("expense to be deleted"));
        assert!(list(&path).expect("list after delete").is_empty());
        let connection = db::open(&path).expect("open");
        let count = |event: &str| -> i64 {
            connection
                .query_row(
                    "SELECT COUNT(*) FROM audit_log WHERE event_type = ?1 AND actor = 'accountant'",
                    [event],
                    |row| row.get(0),
                )
                .expect("audit count")
        };
        assert_eq!(count("expense.create"), 1);
        assert_eq!(count("expense.delete"), 1);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn rejects_invalid_category() {
        let path = test_db_path();
        let mut input = sample_input();
        input.category = "unknown".into();
        assert!(create(&path, input, "accountant").is_err());
    }
}
