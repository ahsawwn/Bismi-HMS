//! EDD and gestation arithmetic. Dates are plain `YYYY-MM-DD` local days.

use chrono::{Duration, NaiveDate};

use crate::errors::AppError;
use crate::models::gynec::Gestation;

/// Naegele's rule: LMP + 280 days.
pub const TERM_DAYS: i64 = 280;

pub fn parse_day(value: &str, field: &str) -> Result<NaiveDate, AppError> {
    let trimmed = value.trim();
    let day = trimmed.get(..10).unwrap_or(trimmed);
    NaiveDate::parse_from_str(day, "%Y-%m-%d")
        .map_err(|_| AppError::Validation(format!("{field} must be a date (YYYY-MM-DD)")))
}

pub fn edd_from_lmp(lmp: NaiveDate) -> NaiveDate {
    lmp + Duration::days(TERM_DAYS)
}

/// LMP may not be in the future.
pub fn validate_lmp(lmp: NaiveDate, today: NaiveDate) -> Result<(), AppError> {
    if lmp > today {
        return Err(AppError::Domain { code: "LMP_IN_FUTURE", message: "LMP cannot be in the future".into() });
    }
    Ok(())
}

/// Gestation on `on`, counted back from the effective EDD (scan EDD first).
/// Before the LMP it is 0w 0d; it is not capped after term.
pub fn gestation_on(edd: NaiveDate, on: NaiveDate) -> Gestation {
    let total = (TERM_DAYS - (edd - on).num_days()).max(0);
    Gestation { weeks: total / 7, days: total % 7, effective_edd: edd.format("%Y-%m-%d").to_string() }
}

pub fn effective_edd(edd: &str, edd_by_scan: Option<&str>) -> Result<NaiveDate, AppError> {
    match edd_by_scan.filter(|value| !value.trim().is_empty()) {
        Some(scan) => parse_day(scan, "eddByScan"),
        None => parse_day(edd, "eddDate"),
    }
}

/// An EDD implied by a scan's gestational age on its scan date.
pub fn edd_from_scan(scan_day: NaiveDate, weeks: i64, days: i64) -> NaiveDate {
    scan_day + Duration::days(TERM_DAYS - (weeks * 7 + days))
}

pub fn label(g: &Gestation) -> String {
    format!("{}w {}d", g.weeks, g.days)
}

/// The host's local day of a SQLite UTC stamp (`YYYY-MM-DD HH:MM:SS`). A scan
/// saved at 01:00 in Pakistan is stamped the previous UTC day.
pub fn local_day_of_utc(stamp: &str) -> Result<NaiveDate, AppError> {
    use chrono::{Local, NaiveDateTime, TimeZone, Utc};
    match NaiveDateTime::parse_from_str(stamp.trim(), "%Y-%m-%d %H:%M:%S") {
        Ok(utc) => Ok(Utc.from_utc_datetime(&utc).with_timezone(&Local).date_naive()),
        Err(_) => parse_day(stamp, "Scan date"),
    }
}
