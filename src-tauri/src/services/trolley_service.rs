//! Emergency trolley: a third inventory stream beside the main pharmacy, with
//! strict batch/expiry tracking. Stock only arrives by restock from the main
//! pharmacy (`stock::restock`, through `pharmacy_service::record_movement_in`)
//! and only leaves by consumption or disposal of an expired batch.

use std::path::Path;

use chrono::{Local, NaiveDate};
use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{settings_repo, trolley_activity_repo, trolley_batch_repo, trolley_repo},
};
use crate::errors::AppError;
use crate::models::trolley::{
    TrolleyBatch, TrolleyItem, TrolleyItemDetail, TrolleySource, TrolleyVisitOption,
};

mod dispose;
mod items;
mod reads;
mod seed;
mod stock;
#[cfg(test)]
mod tests;
mod usage;

pub use dispose::dispose_expired;
pub use items::{create_item, deactivate_item, update_item};
pub use reads::{activity, expiring_soon, low_stock, status};
pub use seed::seed_common_items;
pub use stock::restock;
pub use usage::consume;

/// Who did it: the user id goes on trolley rows, the username on the audit log.
pub struct Actor<'a> {
    pub id: Option<i64>,
    pub name: &'a str,
}

fn today() -> NaiveDate {
    Local::now().date_naive()
}

fn iso(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

fn setting_days(connection: &Connection, key: &str, default: i64) -> Result<i64, AppError> {
    Ok(settings_repo::get(connection, key)?
        .and_then(|value| value.trim().parse::<i64>().ok())
        .filter(|days| (1..=730).contains(days))
        .unwrap_or(default))
}

fn warning_days(connection: &Connection) -> Result<i64, AppError> {
    setting_days(connection, "trolley.expiry_warning_days", 90)
}

fn critical_days(connection: &Connection) -> Result<i64, AppError> {
    setting_days(connection, "trolley.expiry_critical_days", 30)
}

fn load_item(connection: &Connection, id: i64) -> Result<TrolleyItem, AppError> {
    trolley_repo::find_item(connection, &iso(today()), id)?
        .ok_or_else(|| AppError::NotFound(format!("trolley item {id}")))
}

pub fn list_items(db_path: &Path, include_inactive: bool) -> Result<Vec<TrolleyItem>, AppError> {
    trolley_repo::list_items(&db::open(db_path)?, &iso(today()), include_inactive)
}

pub fn get_item_with_batches(db_path: &Path, id: i64) -> Result<TrolleyItemDetail, AppError> {
    let connection = db::open(db_path)?;
    let item = load_item(&connection, id)?;
    let batches: Vec<TrolleyBatch> =
        trolley_batch_repo::list_batches(&connection, today(), Some(id))?;
    Ok(TrolleyItemDetail { item, batches })
}

pub fn list_sources(db_path: &Path) -> Result<Vec<TrolleySource>, AppError> {
    trolley_activity_repo::sources(&db::open(db_path)?)
}

pub fn list_visit_options(db_path: &Path) -> Result<Vec<TrolleyVisitOption>, AppError> {
    trolley_activity_repo::visit_options(&db::open(db_path)?)
}
