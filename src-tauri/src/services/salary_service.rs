use std::path::Path;

use chrono::NaiveDate;

use crate::db::{
    self,
    repositories::{daily_record_repo, salary_payment_repo, staff_repo},
};
use crate::errors::AppError;
use crate::models::salary_payment::{CreateSalaryPayment, SalaryPayment};
use crate::services::audit_service;

const METHODS: [&str; 3] = ["cash", "bank", "online"];

pub fn list(db_path: &Path, month: &str) -> Result<Vec<SalaryPayment>, AppError> {
    validate_month(month)?;
    salary_payment_repo::by_month(&db::open(db_path)?, month)
}

/// Payroll is admin-only (ADMIN_ONLY). Money leaves the hospital, so a shift
/// must be running somewhere: the admin's own or the cashier's.
pub fn create(
    db_path: &Path,
    input: CreateSalaryPayment,
    actor: &str,
) -> Result<SalaryPayment, AppError> {
    validate(&input)?;
    let mut connection = db::open(db_path)?;

    crate::services::shift_service::require_active_session_named(&connection, actor)?;
    let staff = staff_repo::find_by_id(&connection, input.staff_id)?
        .ok_or_else(|| AppError::NotFound(format!("staff {} does not exist", input.staff_id)))?;
    if !staff.active {
        return Err(AppError::Domain {
            code: "STAFF_INACTIVE",
            message: format!("{} is inactive and cannot be paid", staff.name),
        });
    }
    if salary_payment_repo::exists(&connection, input.staff_id, &input.month)? {
        return Err(AppError::Domain {
            code: "PAYMENT_ALREADY_EXISTS",
            message: format!(
                "{} already has a {} payment recorded; edit the existing payment instead",
                staff.name, input.month
            ),
        });
    }

    daily_record_repo::assert_not_finalized(&connection, &input.paid_on)?;
    let transaction = connection.transaction()?;
    let payment = salary_payment_repo::create(&transaction, &input)?;
    audit_service::record_in(
        &transaction,
        "salary_payment.create",
        "salary_payment",
        Some(&payment.id.to_string()),
        &format!(
            "{} payment of {} paisa for {} on {} via {}",
            input.month, input.amount_paise, staff.name, input.paid_on, input.payment_method
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(payment)
}

pub fn delete(db_path: &Path, id: i64, actor: &str) -> Result<bool, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let mut connection = db::open(db_path)?;
    let payment = salary_payment_repo::find_by_id(&connection, id)?;
    if let Some(payment) = &payment {
        daily_record_repo::assert_not_finalized(&connection, &payment.paid_on)?;
    }
    let transaction = connection.transaction()?;
    let deleted = salary_payment_repo::delete(&transaction, id)?;
    if let Some(payment) = payment {
        audit_service::record_in(
            &transaction,
            "salary_payment.delete",
            "salary_payment",
            Some(&id.to_string()),
            &format!(
                "Deleted {} payment of {} paisa on {}",
                payment.month, payment.amount_paise, payment.paid_on
            ),
            Some(actor),
        )?;
    }
    transaction.commit()?;
    Ok(deleted)
}

fn validate(input: &CreateSalaryPayment) -> Result<(), AppError> {
    validate_month(&input.month)?;
    if input.staff_id <= 0 {
        return Err(AppError::Validation("staffId must be positive".into()));
    }
    if input.amount_paise < 0 {
        return Err(AppError::Validation("amount cannot be negative".into()));
    }
    if !METHODS.contains(&input.payment_method.as_str()) {
        return Err(AppError::Validation("invalid payment method".into()));
    }
    if !is_iso_date(&input.paid_on) {
        return Err(AppError::Validation("paidOn must be YYYY-MM-DD".into()));
    }
    Ok(())
}

pub(crate) fn validate_month(month: &str) -> Result<(), AppError> {
    let bytes = month.as_bytes();
    if bytes.len() != 7 || bytes[4] != b'-' {
        return Err(AppError::Validation("month must be YYYY-MM".into()));
    }
    let padded = format!("{month}-01");
    if NaiveDate::parse_from_str(&padded, "%Y-%m-%d").is_err() {
        return Err(AppError::Validation("month must be YYYY-MM".into()));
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
    NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::models::staff::CreateStaff;

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-salary-test-{nanos}.db"))
    }

    fn sample(staff_id: i64) -> CreateSalaryPayment {
        CreateSalaryPayment {
            staff_id,
            month: "2026-11".into(),
            amount_paise: 45_000,
            paid_on: "2026-11-26".into(),
            payment_method: "bank".into(),
            notes: None,
        }
    }

    #[test]
    fn blocks_duplicate_and_inactive_staff_payments() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let staff = staff_repo::create(
            &db::open(&path).expect("connection"),
            &CreateStaff {
                name: "Ayesha".into(),
                role: "nurse".into(),
                phone: None,
                monthly_salary_paise: 45_000,
                joined_on: None,
                notes: None,
                assigned_ward_id: None,
            },
        )
        .expect("create staff");

        // Paying salary needs a running shift somewhere.
        let blocked = create(&path, sample(staff.id), "accountant").expect_err("no shift");
        assert_eq!(blocked.code(), "NO_ACTIVE_SHIFT");
        crate::services::shift_service::open_for_test(&path, "accountant");
        let payment = create(&path, sample(staff.id), "accountant").expect("first payment");
        assert_eq!(payment.staff_name, "Ayesha");
        assert_eq!(list(&path, "2026-11").expect("list").len(), 1);

        let duplicate = create(&path, sample(staff.id), "accountant").expect_err("duplicate");
        match duplicate {
            AppError::Domain { code, .. } => assert_eq!(code, "PAYMENT_ALREADY_EXISTS"),
            other => panic!("unexpected error: {other:?}"),
        }

        staff_repo::set_active(&db::open(&path).expect("connection"), staff.id, false)
            .expect("deactivate");
        let inactive = create(
            &path,
            CreateSalaryPayment {
                month: "2026-12".into(),
                ..sample(staff.id)
            },
            "accountant",
        )
        .expect_err("inactive");
        match inactive {
            AppError::Domain { code, .. } => assert_eq!(code, "STAFF_INACTIVE"),
            other => panic!("unexpected error: {other:?}"),
        }

        assert!(delete(&path, payment.id, "accountant").expect("delete payment"));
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
        assert_eq!(count("salary_payment.create"), 1);
        assert_eq!(count("salary_payment.delete"), 1);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn rejects_invalid_month() {
        assert!(validate_month("2026-13").is_err());
        assert!(validate_month("2026-1").is_err());
        assert!(validate_month("2026-11").is_ok());
    }
}
