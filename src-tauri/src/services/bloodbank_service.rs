//! Blood bank: units received from external banks, cross-match requests,
//! cross-matches and transfusions. Bismi does not collect blood (no donors).
//!
//! NEVER BYPASS: compatibility is enforced here (`compat::is_compatible`) on
//! match, issue and transfusion start; a second, different lab user verifies
//! every cross-match before issue while `bloodbank.require_second_verification`
//! is on; expired units are refused at match, issue and start.

use chrono::{Local, NaiveDate, TimeZone, Utc};
use rusqlite::Connection;

use crate::db::repositories::settings_repo;
use crate::errors::AppError;
use crate::models::bloodbank::{BloodBankSettings, BloodUnit};
use crate::models::role::Capability;
use crate::models::user::SessionUser;

pub mod compat;
mod crossmatch;
pub(crate) mod print;
mod requests;
mod screening;
mod scope;
mod transfusion;
mod units;
pub mod worker;

pub use crossmatch::{issue_units, match_candidates, match_units, verify_crossmatch};
pub use print::{
    crossmatch_report, crossmatch_report_bytes, issue_slip_bytes, issue_slip_pdf, print_issue_slip,
    transfusion_record, transfusion_record_bytes,
};
pub use requests::{
    admission_blood, cancel_request, create_request, list_requests, patient_blood, request_cross_matches,
    visit_blood,
};
pub use screening::{get_donor_screening, save_donor_screening, set_patient_hb};
pub use transfusion::{end_transfusion, list_transfusions, review_reaction, start_transfusion};
pub use units::{
    dashboard, discard_unit, expire_stale_units, expiring_soon, inventory_summary, list_units,
    low_stock_alerts, receive_units, return_unit,
};

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

pub fn iso(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

/// Local midnight today as a SQLite UTC stamp, for "today" counts.
pub(crate) fn local_midnight_utc() -> String {
    let midnight = today().and_hms_opt(0, 0, 0).unwrap_or_default();
    let local = Local.from_local_datetime(&midnight).earliest().unwrap_or_else(Local::now);
    local.with_timezone(&Utc).format("%Y-%m-%d %H:%M:%S").to_string()
}

pub(crate) fn days_until(expiry_on: &str, today: NaiveDate) -> i64 {
    NaiveDate::parse_from_str(expiry_on, "%Y-%m-%d")
        .map(|expiry| (expiry - today).num_days())
        .unwrap_or(i64::MIN / 2)
}

pub(crate) fn is_expired(expiry_on: &str, today: NaiveDate) -> bool {
    days_until(expiry_on, today) < 0
}

/// Fills `days_to_expiry` and hides cost from roles without finance access.
pub(crate) fn present(mut unit: BloodUnit, actor: Option<&SessionUser>) -> BloodUnit {
    unit.days_to_expiry = days_until(&unit.expiry_on, today());
    let finance = actor.is_some_and(|user| {
        user.permissions.contains(&Capability::Finance) && Capability::allowed_for(user.role, Capability::Finance)
    });
    if !finance {
        unit.cost_paise = None;
    }
    unit
}

fn flag(connection: &Connection, key: &str, default: bool) -> Result<bool, AppError> {
    Ok(settings_repo::get(connection, key)?
        .map(|value| value.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(default))
}

fn number(connection: &Connection, key: &str, default: i64, range: (i64, i64)) -> Result<i64, AppError> {
    Ok(settings_repo::get(connection, key)?
        .and_then(|value| value.trim().parse::<i64>().ok())
        .map(|value| value.clamp(range.0, range.1))
        .unwrap_or(default))
}

pub fn load_settings(connection: &Connection) -> Result<BloodBankSettings, AppError> {
    Ok(BloodBankSettings {
        enabled: flag(connection, "bloodbank.enabled", true)?,
        expiry_warning_days: number(connection, "bloodbank.expiry_warning_days", 7, (1, 90))?,
        require_second_verification: flag(connection, "bloodbank.require_second_verification", true)?,
        low_stock_threshold: number(connection, "bloodbank.low_stock_threshold", 4, (0, 100))?,
        require_reaction_review: flag(connection, "bloodbank.require_reaction_review", true)?,
    })
}

pub fn get_settings(db_path: &std::path::Path) -> Result<BloodBankSettings, AppError> {
    load_settings(&crate::db::open(db_path)?)
}

/// Writes are refused while the blood bank is switched off. Reads stay open.
pub(crate) fn ensure_enabled(connection: &Connection) -> Result<BloodBankSettings, AppError> {
    let settings = load_settings(connection)?;
    if settings.enabled {
        Ok(settings)
    } else {
        Err(AppError::Domain {
            code: "BLOODBANK_DISABLED",
            message: "The blood bank is switched off in Settings → Blood Bank".into(),
        })
    }
}

pub(crate) fn domain(code: &'static str, message: impl Into<String>) -> AppError {
    AppError::Domain { code, message: message.into() }
}

pub(crate) fn clean(value: Option<&str>) -> Option<String> {
    value.map(str::trim).filter(|value| !value.is_empty()).map(str::to_owned)
}

#[cfg(test)]
#[path = "bloodbank_service/tests.rs"]
mod tests;
