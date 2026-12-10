//! Doctor and staff commission shares. Accrual: a share is earned on the
//! business day of the visit whose non-voided charge it comes from, at the rate
//! in force that day (`share_rates`), never on payment date and never
//! retroactively. Base salary is monthly and only shown beside it.

use std::path::Path;

use chrono::NaiveDate;
use rusqlite::Connection;

use crate::db::{
    self,
    repositories::earnings_repo::{self, config, visits, DayTotals},
};
use crate::errors::AppError;
use crate::models::earnings::{Compensation, DayEarnings, EarningsRow, EarningsVisit, MyEarnings};
use crate::models::user::{Role, SessionUser};

pub mod compensation;
mod rows;

pub use compensation::{
    doctor_compensation, save_doctor_compensation, save_staff_compensation, staff_compensation,
};
use rows::{doctor_row, rate_on, share_of, staff_row};

const MAX_RANGE_DAYS: i64 = 92;

pub fn today() -> String {
    chrono::Local::now().date_naive().format("%Y-%m-%d").to_string()
}

fn parse_day(value: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| AppError::Validation(format!("{value} is not a YYYY-MM-DD date")))
}

/// Defaults to today; refuses a reversed or over-long range.
fn range(from: Option<&str>, to: Option<&str>) -> Result<(String, String), AppError> {
    let from = from.filter(|v| !v.trim().is_empty()).map(str::to_owned).unwrap_or_else(today);
    let to = to.filter(|v| !v.trim().is_empty()).map(str::to_owned).unwrap_or_else(|| from.clone());
    let (start, end) = (parse_day(&from)?, parse_day(&to)?);
    if end < start {
        return Err(AppError::Validation("the end date is before the start date".into()));
    }
    if (end - start).num_days() >= MAX_RANGE_DAYS {
        return Err(AppError::Validation(format!("choose at most {MAX_RANGE_DAYS} days")));
    }
    Ok((from, to))
}

fn doctor_rows(conn: &Connection, doctor: &Compensation, from: &str, to: &str) -> Result<Vec<EarningsRow>, AppError> {
    let rates = config::rates_for(conn, "doctor", doctor.subject_id)?;
    let totals = earnings_repo::doctor_day_totals(conn, Some(doctor.subject_id), from, to)?;
    Ok(totals.iter().map(|t| doctor_row(doctor, t, rate_on(&rates, &t.day))).collect())
}

fn staff_rows(conn: &Connection, staff: &Compensation, from: &str, to: &str) -> Result<Vec<EarningsRow>, AppError> {
    let rates = config::rates_for(conn, "staff", staff.subject_id)?;
    let totals = earnings_repo::lab_day_totals(conn, from, to)?;
    Ok(totals.iter().map(|t| staff_row(staff, t, rate_on(&rates, &t.day))).collect())
}

/// Admin end-of-day view: every doctor with a share, money or base salary, and
/// every staff member whose share is on that day.
pub fn all_for_date(db_path: &Path, date: Option<&str>) -> Result<DayEarnings, AppError> {
    let (day, _) = range(date, date)?;
    let conn = db::open(db_path)?;
    let totals = earnings_repo::doctor_day_totals(&conn, None, &day, &day)?;
    let mut out = Vec::new();
    for doctor in config::doctors(&conn)? {
        let rates = config::rates_for(&conn, "doctor", doctor.subject_id)?;
        let rate = rate_on(&rates, &day);
        let empty = DayTotals { subject_id: doctor.subject_id, day: day.clone(), ..Default::default() };
        let t = totals.iter().find(|t| t.subject_id == doctor.subject_id).unwrap_or(&empty);
        let row = doctor_row(&doctor, t, rate);
        let billed = row.consultation_billed_paise + row.lab_billed_paise + row.home_visit_billed_paise;
        if row.share_enabled || billed > 0 || doctor.base_salary_paise > 0 {
            out.push(row);
        }
    }
    let lab = earnings_repo::lab_day_totals(&conn, &day, &day)?;
    let empty = DayTotals { day: day.clone(), ..Default::default() };
    for staff in config::sharing_staff(&conn)? {
        let rates = config::rates_for(&conn, "staff", staff.subject_id)?;
        if rate_on(&rates, &day).is_some_and(|r| r.enabled) {
            out.push(staff_row(&staff, lab.first().unwrap_or(&empty), rate_on(&rates, &day)));
        }
    }
    let total_share_paise = out.iter().map(|r| r.total_share_paise).sum();
    Ok(DayEarnings { date: day, rows: out, total_share_paise })
}

pub fn doctor_range(db_path: &Path, doctor_id: i64, from: Option<&str>, to: Option<&str>) -> Result<Vec<EarningsRow>, AppError> {
    let (from, to) = range(from, to)?;
    let conn = db::open(db_path)?;
    let doctor = config::doctor(&conn, doctor_id)?.ok_or_else(|| AppError::NotFound(format!("doctor {doctor_id}")))?;
    doctor_rows(&conn, &doctor, &from, &to)
}

/// The signed-in user's own earnings: their doctor record, else their staff
/// record. Accountants and other salaried staff get base salary only.
pub fn my_earnings(db_path: &Path, actor: &SessionUser, from: Option<&str>, to: Option<&str>) -> Result<MyEarnings, AppError> {
    let (from, to) = range(from, to)?;
    let conn = db::open(db_path)?;
    let (kind, subject, mut days) = match (actor.doctor_id, actor.staff_id) {
        (Some(id), _) => {
            let doctor = config::doctor(&conn, id)?.ok_or_else(|| AppError::NotFound(format!("doctor {id}")))?;
            let days = doctor_rows(&conn, &doctor, &from, &to)?;
            ("doctor", Some(doctor), days)
        }
        (None, Some(id)) => {
            let staff = config::staff(&conn, id)?.ok_or_else(|| AppError::NotFound(format!("staff {id}")))?;
            let days = if actor.role == Role::Accountant { Vec::new() } else { staff_rows(&conn, &staff, &from, &to)? };
            ("staff", Some(staff), days)
        }
        _ => ("none", None, Vec::new()),
    };
    if kind == "staff" {
        days.iter_mut().for_each(rows::hide_revenue);
    }
    let rate_type = if kind == "doctor" { "doctor" } else { "staff" };
    let rates = match &subject {
        Some(s) => config::rates_for(&conn, rate_type, s.subject_id)?,
        None => Vec::new(),
    };
    // Hide the card for base-only people: no share on at any point of the range.
    let show = actor.role != Role::Accountant
        && (rate_on(&rates, &to).is_some_and(|r| r.enabled) || days.iter().any(|d| d.share_enabled));
    Ok(MyEarnings {
        kind: kind.into(),
        show,
        total_share_paise: days.iter().map(|d| d.total_share_paise).sum(),
        base_salary_monthly_paise: subject.map_or(0, |s| s.base_salary_paise),
        from,
        to,
        days,
    })
}

/// The visits behind one person's share on a day. `own` hides lab revenue
/// amounts from a staff member reading their own lab share.
pub fn visits_for(db_path: &Path, subject_type: &str, subject_id: i64, date: &str, own: bool) -> Result<Vec<EarningsVisit>, AppError> {
    let (day, _) = range(Some(date), Some(date))?;
    let conn = db::open(db_path)?;
    let doctor = match subject_type {
        "doctor" => true,
        "staff" => false,
        _ => return Err(AppError::Validation("subjectType must be doctor or staff".into())),
    };
    let rates = config::rates_for(&conn, subject_type, subject_id)?;
    let rate = rate_on(&rates, &day).filter(|r| r.enabled).cloned().unwrap_or_default();
    let list = if doctor { visits::for_doctor(&conn, subject_id, &day)? } else { visits::with_lab(&conn, &day)? };
    Ok(list
        .into_iter()
        .map(|v| {
            let share = if doctor {
                share_of(v.consult, rate.consultation) + share_of(v.lab, rate.lab) + share_of(v.home, rate.home_visit)
            } else {
                share_of(v.lab, rate.lab)
            };
            let hide = own && !doctor;
            EarningsVisit {
                visit_id: v.visit_id,
                patient_name: v.patient_name,
                visit_type: v.visit_type,
                doctor_name: v.doctor_name,
                consultation_paise: v.consult,
                lab_paise: if hide { 0 } else { v.lab },
                home_visit_paise: v.home,
                share_paise: share,
            }
        })
        .collect())
}

/// The visits behind the caller's own share.
pub fn my_visits(db_path: &Path, actor: &SessionUser, date: &str) -> Result<Vec<EarningsVisit>, AppError> {
    match (actor.doctor_id, actor.staff_id) {
        (Some(id), _) => visits_for(db_path, "doctor", id, date, true),
        (None, Some(id)) if actor.role != Role::Accountant => visits_for(db_path, "staff", id, date, true),
        _ => Ok(Vec::new()),
    }
}

#[cfg(test)]
mod tests;
