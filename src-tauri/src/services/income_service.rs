use std::path::Path;

use crate::db::{
    self,
    repositories::{daily_record_repo, income_repo},
};
use crate::errors::AppError;
use crate::models::income::{CreateIncome, Income};
use crate::services::audit_service;

pub fn list(db_path: &Path) -> Result<Vec<Income>, AppError> {
    income_repo::list(&db::open(db_path)?)
}

pub fn create(db_path: &Path, input: CreateIncome, actor: &str) -> Result<Income, AppError> {
    validate(&input)?;
    let mut connection = db::open(db_path)?;
    daily_record_repo::assert_not_finalized(&connection, &input.received_on)?;
    crate::services::shift_service::require_active_session_named(&connection, actor)?;
    let transaction = connection.transaction()?;
    let income = income_repo::create(&transaction, &input)?;
    audit_service::record_in(
        &transaction,
        "income.create",
        "income",
        Some(&income.id.to_string()),
        &format!(
            "{} of {} paisa on {} via {}",
            input.source, input.amount_paise, input.received_on, input.payment_method
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(income)
}

pub fn delete(db_path: &Path, id: i64, actor: &str) -> Result<bool, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let mut connection = db::open(db_path)?;
    let income = income_repo::find_by_id(&connection, id)?;
    if let Some(income) = &income {
        daily_record_repo::assert_not_finalized(&connection, &income.received_on)?;
    }
    let transaction = connection.transaction()?;
    let deleted = income_repo::delete(&transaction, id)?;
    if let Some(income) = income {
        audit_service::record_in(
            &transaction,
            "income.delete",
            "income",
            Some(&id.to_string()),
            &format!(
                "Deleted {} of {} paisa on {}",
                income.source, income.amount_paise, income.received_on
            ),
            Some(actor),
        )?;
    }
    transaction.commit()?;
    Ok(deleted)
}

fn validate(input: &CreateIncome) -> Result<(), AppError> {
    let source = input.source.trim();
    if source.is_empty() || source.len() > 100 {
        return Err(AppError::Validation(
            "source must be 1-100 characters".into(),
        ));
    }
    let description = input.description.trim();
    if description.is_empty() || description.len() > 200 {
        return Err(AppError::Validation(
            "description must be 1-200 characters".into(),
        ));
    }
    if input.amount_paise < 0 {
        return Err(AppError::Validation("amount cannot be negative".into()));
    }
    if !matches!(input.payment_method.as_str(), "cash" | "bank" | "online") {
        return Err(AppError::Validation("invalid payment method".into()));
    }
    if !is_iso_date(&input.received_on) {
        return Err(AppError::Validation("receivedOn must be YYYY-MM-DD".into()));
    }
    Ok(())
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let Ok(date) = chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d") else {
        return false;
    };
    date.format("%Y-%m-%d").to_string() == value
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
        std::env::temp_dir().join(format!("bismi-income-test-{nanos}.db"))
    }

    fn sample() -> CreateIncome {
        CreateIncome {
            source: "Donation".into(),
            description: "Friday collection".into(),
            amount_paise: 25_000,
            payment_method: "cash".into(),
            received_on: "2026-11-26".into(),
        }
    }

    #[test]
    fn create_list_delete_round_trip() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        crate::services::shift_service::open_for_test(&path, "accountant");
        let created = create(&path, sample(), "accountant").expect("create");
        assert_eq!(created.amount_paise, 25_000);
        assert_eq!(created.payment_method, "cash");
        assert_eq!(list(&path).expect("list").len(), 1);
        assert!(delete(&path, created.id, "accountant").expect("delete"));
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
        assert_eq!(count("income.create"), 1);
        assert_eq!(count("income.delete"), 1);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn rejects_invalid_payment_method() {
        let path = test_db_path();
        let mut input = sample();
        input.payment_method = "cheque".into();
        assert!(create(&path, input, "accountant").is_err());
    }

    #[test]
    fn finalized_day_rejects_late_income() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let connection = db::open(&path).expect("connection");
        let record = daily_record_repo::create(&connection, "2026-11-26", 0).expect("day record");
        daily_record_repo::finalize(&connection, record.id, "admin", None, 0, 0, 0, 0, 0)
            .expect("finalize");
        drop(connection);

        let error =
            create(&path, sample(), "accountant").expect_err("finalized day must reject income");
        assert!(matches!(
            error,
            AppError::Domain { code, .. } if code == "DAY_FINALIZED"
        ));
        std::fs::remove_file(path).ok();
    }
}
