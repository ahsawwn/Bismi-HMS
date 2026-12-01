use std::net::IpAddr;
use std::path::Path;

use chrono::NaiveDate;

use crate::db::{
    self,
    repositories::{daily_record_repo, shift_repo},
};
use crate::errors::AppError;
use crate::models::role::RoleProfile;
use crate::models::shift::{CloseShift, OpenShift, Shift, ShiftContext};
use crate::models::user::SessionUser;
use crate::services::{attendance_service, audit_service, otp_service, shift_definition_service};

#[cfg(test)]
mod delete_tests;

pub fn active(db_path: &Path) -> Result<Option<Shift>, AppError> {
    shift_repo::active(&db::open(db_path)?)
}

/// Money-free view of the open shift for the shared app shell.
pub fn context(db_path: &Path) -> Result<Option<ShiftContext>, AppError> {
    Ok(
        shift_repo::active(&db::open(db_path)?)?.map(|shift| ShiftContext {
            id: shift.id,
            shift_type: shift.shift_type,
            business_date: shift.business_date,
            opened_at: shift.opened_at,
        }),
    )
}

pub fn list(db_path: &Path) -> Result<Vec<Shift>, AppError> {
    shift_repo::list(&db::open(db_path)?)
}

pub fn open(db_path: &Path, input: OpenShift) -> Result<Shift, AppError> {
    validate_date(&input.business_date)?;
    validate_money(input.opening_cash_paise, "opening cash")?;

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    shift_definition_service::ensure_active(&transaction, &input.shift_type)?;
    if shift_repo::active(&transaction)?.is_some() {
        return Err(AppError::Domain {
            code: "SHIFT_ALREADY_OPEN",
            message: "Close the current shift before opening another".into(),
        });
    }
    daily_record_repo::assert_not_finalized(&transaction, &input.business_date)?;
    let shift = shift_repo::open(&transaction, &input)?;
    audit_service::record_in(
        &transaction,
        "shift.open",
        "shift",
        Some(&shift.id.to_string()),
        &format!(
            "Opened {} shift for {} with {} paisa",
            shift.shift_type, shift.business_date, shift.opening_cash_paise
        ),
        Some(input.opened_by.as_deref().unwrap_or("unknown")),
    )?;
    transaction.commit()?;
    Ok(shift)
}

/// Admin closes directly. Everyone else needs a reception-issued OTP, spent in
/// the same transaction as the close; the closer is checked out with it too.
pub fn close(
    db_path: &Path,
    input: CloseShift,
    actor: &SessionUser,
    client_ip: IpAddr,
) -> Result<Shift, AppError> {
    let result = close_inner(db_path, input, actor, client_ip);
    otp_service::after_attempt(db_path, actor.id, result)
}

fn close_inner(
    db_path: &Path,
    input: CloseShift,
    actor: &SessionUser,
    client_ip: IpAddr,
) -> Result<Shift, AppError> {
    let closed_by = actor.username.as_str();
    let needs_otp = actor.role != RoleProfile::Admin;
    if needs_otp && input.otp_code.as_deref().is_none_or(|code| code.trim().is_empty()) {
        return Err(otp_service::required());
    }
    if input.shift_id <= 0 {
        return Err(AppError::Validation("shiftId must be positive".into()));
    }
    validate_money(input.actual_cash_paise, "actual cash")?;

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let shift = shift_repo::find_by_id(&transaction, input.shift_id)?
        .ok_or_else(|| AppError::NotFound(format!("shift {}", input.shift_id)))?;
    if shift.closed_at.is_some() {
        return Err(AppError::Domain {
            code: "SHIFT_ALREADY_CLOSED",
            message: "This shift is already closed and cannot be changed".into(),
        });
    }
    let open_visits = shift_repo::open_visit_ids(&transaction, input.shift_id)?;
    if !open_visits.is_empty() {
        let ids = open_visits
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(AppError::Domain {
            code: "SHIFT_HAS_OPEN_VISITS",
            message: format!("Complete or cancel these visits before closing the shift: {ids}"),
        });
    }
    let otp_id = match (needs_otp, input.otp_code.as_deref()) {
        (true, Some(code)) => Some(otp_service::consume_in(&transaction, actor.id, code)?),
        _ => None,
    };
    let shift = shift_repo::close(&transaction, &input, closed_by)?;
    if let Some(otp_id) = otp_id {
        attendance_service::check_out_in(&transaction, actor.id, client_ip, otp_id)?;
    }
    audit_service::record_in(
        &transaction,
        "shift.close",
        "shift",
        Some(&shift.id.to_string()),
        &format!(
            "Closed {} shift for {} with {} paisa counted",
            shift.shift_type, shift.business_date, input.actual_cash_paise
        ),
        Some(closed_by),
    )?;
    transaction.commit()?;
    Ok(shift)
}

/// Admin-only removal of a mistaken open shift. A closed shift is a financial
/// record, and shifts with visits, expenses or payments are kept for the day book.
pub fn delete(db_path: &Path, id: i64, actor: &str) -> Result<bool, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let shift = shift_repo::find_by_id(&transaction, id)?
        .ok_or_else(|| AppError::NotFound(format!("shift {id}")))?;
    if shift.closed_at.is_some() {
        return Err(AppError::Domain {
            code: "SHIFT_ALREADY_CLOSED",
            message: "A closed shift is a financial record and cannot be deleted".into(),
        });
    }
    if shift_repo::linked_count(&transaction, id)? > 0 {
        return Err(AppError::Domain {
            code: "SHIFT_HAS_RECORDS",
            message: "A shift with visits, expenses or payments is kept for the day book".into(),
        });
    }
    let deleted = shift_repo::delete(&transaction, id)?;
    audit_service::record_in(
        &transaction,
        "shift.delete",
        "shift",
        Some(&id.to_string()),
        &format!(
            "Deleted {} shift for {}",
            shift.shift_type, shift.business_date
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(deleted)
}

fn validate_date(value: &str) -> Result<(), AppError> {
    if NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok() {
        Ok(())
    } else {
        Err(AppError::Validation(
            "businessDate must be YYYY-MM-DD".into(),
        ))
    }
}

fn validate_money(value: i64, label: &str) -> Result<(), AppError> {
    if value < 0 {
        Err(AppError::Validation(format!("{label} cannot be negative")))
    } else {
        Ok(())
    }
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
        std::env::temp_dir().join(format!("bismi-shift-test-{nanos}.db"))
    }

    fn open_shift(path: &Path) -> Shift {
        open(
            path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: Some("admin".into()),
                opening_cash_paise: 100_000,
            },
        )
        .expect("open shift")
    }

    #[test]
    fn enforces_one_open_shift() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let shift = open_shift(&path);
        let second = open(
            &path,
            OpenShift {
                shift_type: "evening".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        );
        assert!(matches!(
            second,
            Err(AppError::Domain {
                code: "SHIFT_ALREADY_OPEN",
                ..
            })
        ));
        close(
            &path,
            CloseShift {
                shift_id: shift.id,
                actual_cash_paise: 100_000,
                notes: None,
                otp_code: None,
            },
            &crate::models::user::SessionUser::test_as(1, "admin", "Admin", crate::models::role::RoleProfile::Admin, None),
            crate::services::lan_guard::loopback(),
        )
        .expect("close");
        let connection = db::open(&path).expect("open");
        let count = |event: &str, actor: &str| -> i64 {
            connection
                .query_row(
                    "SELECT COUNT(*) FROM audit_log WHERE event_type = ?1 AND actor = ?2",
                    [event, actor],
                    |row| row.get(0),
                )
                .expect("audit count")
        };
        assert_eq!(count("shift.open", "admin"), 1);
        assert_eq!(count("shift.close", "admin"), 1);
        drop(connection);
        assert!(open_shift(&path).id > shift.id);
        std::fs::remove_file(path).ok();
    }
}
