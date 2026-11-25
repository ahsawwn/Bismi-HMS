use std::path::Path;

use chrono::{Duration, NaiveDate};

use crate::db::{self, repositories::{dashboard_repo, shift_repo}};
use crate::errors::AppError;
use crate::models::dashboard::{
    CategoryPoint, DashboardSummary, DayPoint, DoctorPoint, TodaySummary,
};

pub fn summary(db_path: &Path) -> Result<DashboardSummary, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;

    let today = dashboard_repo::local_today(&transaction)?;
    let (visits, completed_visits, revenue_paise, cash_paise) =
        dashboard_repo::visit_totals(&transaction, &today)?;
    let expenses_paise = dashboard_repo::expenses_on(&transaction, &today)?;

    let start = NaiveDate::parse_from_str(&today, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("invalid local date".into()))?
        - Duration::days(6);
    let mut last_7_days = Vec::with_capacity(7);
    for offset in 0..7 {
        let date = (start + Duration::days(offset)).format("%Y-%m-%d").to_string();
        let (revenue_paise, visits) = dashboard_repo::day_totals(&transaction, &date)?;
        last_7_days.push(DayPoint {
            date,
            revenue_paise,
            visits,
        });
    }

    let category_split_today = dashboard_repo::category_split(&transaction, &today)?
        .into_iter()
        .map(|(category, amount_paise)| CategoryPoint {
            category,
            amount_paise,
        })
        .collect();
    let top_doctors_this_week = dashboard_repo::top_doctors(
        &transaction,
        &start.format("%Y-%m-%d").to_string(),
    )?
    .into_iter()
    .map(|(doctor_name, visits, revenue_paise)| DoctorPoint {
        doctor_name,
        visits,
        revenue_paise,
    })
    .collect();

    let active_shift = shift_repo::active(&transaction)?;
    let recent_visits = dashboard_repo::recent_visits(&transaction, 5)?;
    let open_visits = dashboard_repo::open_visit_count(&transaction)?;

    let mut alerts = Vec::new();
    if active_shift.is_none() {
        alerts.push("No shift is open. Open a shift before recording visits.".to_string());
    }
    if open_visits > 0 {
        alerts.push(format!(
            "{open_visits} visit(s) are still open and must be completed or cancelled before the shift can close."
        ));
    }
    if expenses_paise > revenue_paise {
        alerts.push("Today's expenses are higher than today's revenue.".to_string());
    }

    transaction.commit()?;

    Ok(DashboardSummary {
        active_shift,
        today: TodaySummary {
            visits,
            completed_visits,
            revenue_paise,
            cash_paise,
            expenses_paise,
            net_paise: revenue_paise - expenses_paise,
        },
        last_7_days,
        category_split_today,
        top_doctors_this_week,
        recent_visits,
        alerts,
    })
}
