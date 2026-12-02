//! Trolley overviews: shortfalls, expiry watch, status for the dashboard and
//! the activity log.

use std::path::Path;

use chrono::NaiveDate;

use super::{critical_days, iso, today, warning_days};
use crate::db::{
    self,
    repositories::{trolley_activity_repo, trolley_batch_repo, trolley_repo},
};
use crate::errors::AppError;
use crate::models::trolley::{TrolleyActivity, TrolleyBatch, TrolleyItem, TrolleyStatus};

/// Active items below their minimum, largest shortfall first.
pub fn low_stock(db_path: &Path) -> Result<Vec<TrolleyItem>, AppError> {
    let mut items: Vec<TrolleyItem> =
        trolley_repo::list_items(&db::open(db_path)?, &iso(today()), false)?
            .into_iter()
            .filter(|item| item.needs_restock)
            .collect();
    items.sort_by_key(|item| std::cmp::Reverse(item.min_qty - item.usable_qty));
    Ok(items)
}

/// Batches with stock that expire within the warning window, soonest first.
/// Already-expired batches are included (flagged `expired`) so they get disposed.
pub fn expiring_soon(db_path: &Path) -> Result<Vec<TrolleyBatch>, AppError> {
    let connection = db::open(db_path)?;
    let window = warning_days(&connection)?;
    Ok(
        trolley_batch_repo::list_batches(&connection, today(), None)?
            .into_iter()
            .filter(|batch| batch.days_to_expiry <= window)
            .collect(),
    )
}

pub fn status(db_path: &Path) -> Result<TrolleyStatus, AppError> {
    let connection = db::open(db_path)?;
    let warning = warning_days(&connection)?;
    let critical = critical_days(&connection)?.min(warning);
    let items = trolley_repo::list_items(&connection, &iso(today()), false)?;
    let batches = trolley_batch_repo::list_batches(&connection, today(), None)?;
    let count =
        |keep: &dyn Fn(&TrolleyBatch) -> bool| batches.iter().filter(|b| keep(b)).count() as i64;
    Ok(TrolleyStatus {
        item_count: items.len() as i64,
        low_count: items.iter().filter(|item| item.needs_restock).count() as i64,
        empty_count: items.iter().filter(|item| item.usable_qty == 0).count() as i64,
        expiring_count: count(&|b| (0..=warning).contains(&b.days_to_expiry)),
        critical_count: count(&|b| (0..=critical).contains(&b.days_to_expiry)),
        expired_count: count(&|b| b.expired),
        warning_days: warning,
        critical_days: critical,
    })
}

/// Restocks, consumptions and disposals, newest first. Dates are local.
pub fn activity(
    db_path: &Path,
    date_from: Option<String>,
    date_to: Option<String>,
    limit: Option<i64>,
) -> Result<Vec<TrolleyActivity>, AppError> {
    let date_from = valid_date(date_from, "dateFrom")?;
    let date_to = valid_date(date_to, "dateTo")?;
    if let (Some(from), Some(to)) = (&date_from, &date_to) {
        if from > to {
            return Err(AppError::Validation(
                "dateFrom must be on or before dateTo".into(),
            ));
        }
    }
    let limit = limit.unwrap_or(2000).clamp(1, 5000);
    trolley_activity_repo::activity(
        &db::open(db_path)?,
        date_from.as_deref(),
        date_to.as_deref(),
        limit,
    )
}

fn valid_date(value: Option<String>, label: &str) -> Result<Option<String>, AppError> {
    match value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
    {
        Some(text) => NaiveDate::parse_from_str(&text, "%Y-%m-%d")
            .map(|date| Some(iso(date)))
            .map_err(|_| AppError::Validation(format!("{label} must be YYYY-MM-DD"))),
        None => Ok(None),
    }
}
