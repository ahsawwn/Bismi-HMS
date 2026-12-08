//! Read-only phone "Today" board for admin and reception, follow-up
//! appointments, and the month's most-ordered lab tests. Nothing here writes.

use std::path::Path;

use chrono::NaiveDate;

use crate::db::{
    self,
    repositories::{
        dashboard_repo, lab_catalog_repo, owner_repo, pharmacy_repo, print_request_repo,
        today_repo,
    },
};
use crate::errors::AppError;
use crate::models::payment::MethodTotals;
use crate::models::today::{AdminTodaySummary, Appointment, FrequentLabTest, TodayAlerts};

const ACTIVITY_LIMIT: i64 = 15;
const FREQUENT_LIMIT: i64 = 20;

/// One aggregate for the phone Today tab (`get_admin_today_summary`).
pub fn admin_summary(db_path: &Path) -> Result<AdminTodaySummary, AppError> {
    let conn = db::open(db_path)?;
    let date = dashboard_repo::local_today(&conn)?;
    let rows = today_repo::revenue_by_method(&conn, &date)?;
    let revenue_total_paise = rows.values().sum();
    let revenue = MethodTotals::from_rows(rows.into_iter().collect());
    let (patients_today, visits_today) = today_repo::visit_counts(&conn, &date)?;
    let (tokens_issued, tokens_waiting, tokens_in_consult) = today_repo::token_counts(&conn, &date)?;
    let (outstanding_paise, outstanding_patients, _) = today_repo::outstanding(&conn, None)?;
    let (unpaid_today_paise, _, unpaid_visits_today) =
        today_repo::outstanding(&conn, Some(&date))?;
    Ok(AdminTodaySummary {
        shifts: today_repo::open_shifts(&conn)?,
        revenue_by_method: revenue.0,
        revenue_total_paise,
        patients_today,
        visits_today,
        tokens_issued,
        tokens_waiting,
        tokens_in_consult,
        outstanding_paise,
        outstanding_patients,
        unpaid_visits_today,
        unpaid_today_paise,
        appointments_today: today_repo::count_appointments(&conn, &date)?,
        alerts: TodayAlerts {
            lab_reports_ready: today_repo::lab_completed_on(&conn, &date)?,
            lab_pending: owner_repo::lab_pending(&conn)?,
            print_pending: print_request_repo::count_pending(&conn)?,
            tasks_unassigned: today_repo::open_tasks(&conn)?,
            low_stock: pharmacy_repo::low_stock_count(&conn)?,
        },
        activity: today_repo::activity(&conn, &date, ACTIVITY_LIMIT)?,
        business_date: date,
    })
}

/// Visits whose follow-up falls on `date` (`YYYY-MM-DD`; blank = today).
pub fn appointments_for_date(db_path: &Path, date: Option<&str>) -> Result<Vec<Appointment>, AppError> {
    let conn = db::open(db_path)?;
    let date = match date.map(str::trim).filter(|d| !d.is_empty()) {
        Some(d) => {
            NaiveDate::parse_from_str(d, "%Y-%m-%d")
                .map_err(|_| AppError::Validation("date must be YYYY-MM-DD".into()))?;
            d.to_string()
        }
        None => dashboard_repo::local_today(&conn)?,
    };
    today_repo::appointments(&conn, &date)
}

/// The top tests ordered on their own this month (`list_frequent_lab_tests`).
pub fn frequent_lab_tests(db_path: &Path) -> Result<Vec<FrequentLabTest>, AppError> {
    let conn = db::open(db_path)?;
    lab_catalog_repo::frequent_tests(&conn, FREQUENT_LIMIT)
}

#[cfg(test)]
#[path = "today_service_tests.rs"]
mod tests;
