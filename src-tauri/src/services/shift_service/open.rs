//! Opening a shift: a new shift row, its first session, lateness against the
//! roster, and the link to the user's open attendance record.

use std::path::Path;

use chrono::{Duration, Local, NaiveDate, NaiveDateTime};

use crate::db::{
    self,
    repositories::{daily_record_repo, shift_repo, shift_session_repo},
};
use crate::errors::AppError;
use crate::models::shift::{OpenShift, Shift};
use crate::services::{audit_service, shift_definition_service};

use super::{late, validate_date, validate_money};
#[cfg(test)]
use super::tests;

/// Opens a new shift for `input.opened_by` with its first session. Refused
/// while that user still has an open or paused shift. Test-only: the desk
/// goes through `open_for_signed_in`, which also checks the business date.
#[cfg(test)]
pub fn open(db_path: &Path, input: OpenShift) -> Result<Shift, AppError> {
    open_at(db_path, input, Local::now().naive_local())
}

/// The desk entry point. A shift's business date decides which day book its
/// money lands in, so staff may only open today's, or yesterday's for a night
/// shift opened after midnight. Never a future day, never an older one.
pub fn open_for_signed_in(db_path: &Path, input: OpenShift) -> Result<Shift, AppError> {
    let now = Local::now().naive_local();
    check_business_date(&input.business_date, now.date())?;
    open_at(db_path, input, now)
}

fn check_business_date(business_date: &str, today: NaiveDate) -> Result<(), AppError> {
    validate_date(business_date)?;
    let date = NaiveDate::parse_from_str(business_date, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("business date must be YYYY-MM-DD".into()))?;
    if date > today || date < today - Duration::days(1) {
        return Err(AppError::Domain {
            code: "SHIFT_DATE_OUT_OF_RANGE",
            message: format!(
                "A shift can only be opened for today ({today}) or, for a night shift, yesterday"
            ),
        });
    }
    Ok(())
}

pub fn open_at(db_path: &Path, input: OpenShift, now: NaiveDateTime) -> Result<Shift, AppError> {
    validate_date(&input.business_date)?;
    validate_money(input.opening_cash_paise, "opening cash")?;
    let username = input.opened_by.clone().unwrap_or_default();

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let user_id = match shift_session_repo::user_id_for(&transaction, &username)? {
        Some(id) => id,
        #[cfg(test)]
        None => tests::ensure_user(&transaction, &username),
        #[cfg(not(test))]
        None => {
            return Err(AppError::Validation(
                "the shift must be opened by a signed-in user".into(),
            ))
        }
    };
    shift_definition_service::ensure_active(&transaction, &input.shift_type)?;
    // Same predicate as the gate (`context_for`): any open row blocks, and
    // the error says which state it is in so the client shows that dialog.
    if let Some(existing) = shift_repo::open_for_user(&transaction, user_id)? {
        return Err(super::recovery::already_open(&transaction, &existing)?);
    }
    daily_record_repo::assert_not_finalized(&transaction, &input.business_date)?;
    let stamp = late::stamp(&transaction, user_id, &input.business_date, now)?;
    let shift = shift_repo::open_stamped(&transaction, &input, &stamp)?;
    let session = shift_session_repo::start(&transaction, shift.id, user_id, Some(input.opening_cash_paise))?;
    shift_session_repo::link_attendance(&transaction, user_id, session.id)?;
    let late_note = if shift.late_minutes > 0 {
        format!(", {} min late", shift.late_minutes)
    } else {
        String::new()
    };
    audit_service::record_in(
        &transaction,
        "shift.open",
        "shift",
        Some(&shift.id.to_string()),
        &format!(
            "Opened {} shift for {} with {} paisa{late_note}",
            shift.shift_type, shift.business_date, shift.opening_cash_paise
        ),
        Some(&username),
    )?;
    transaction.commit()?;
    Ok(shift)
}

/// Test fixture: opens today's morning shift for `username` (account created
/// on the fly) so gated actions in older tests have a running session.
#[cfg(test)]
pub fn open_for_test(db_path: &Path, username: &str) -> Shift {
    open(
        db_path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: Local::now().format("%Y-%m-%d").to_string(),
            opened_by: Some(username.into()),
            opening_cash_paise: 0,
        },
    )
    .expect("test shift")
}

#[cfg(test)]
mod date_tests {
    use super::check_business_date;
    use chrono::NaiveDate;

    #[test]
    fn only_today_or_yesterday_can_be_opened() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 6).unwrap();
        assert!(check_business_date("2026-12-06", today).is_ok());
        assert!(check_business_date("2026-12-05", today).is_ok());
        for date in ["2026-12-07", "2026-12-04", "2026-11-01", "2030-01-01"] {
            assert_eq!(check_business_date(date, today).unwrap_err().code(), "SHIFT_DATE_OUT_OF_RANGE", "{date}");
        }
    }
}
