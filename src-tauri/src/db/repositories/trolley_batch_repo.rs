//! Trolley batch reads. `expired` and `days_to_expiry` are worked out
//! against the caller's "today".

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::trolley::TrolleyBatch;

const BATCH_SELECT: &str = "SELECT s.id, s.trolley_item_id, i.name, s.batch_no, s.expiry_on, \
     s.qty, s.source_pharmacy_item_id, p.name, \
     (SELECT r.from_pharmacy_batch_no FROM trolley_restocks r \
      WHERE r.trolley_stock_id = s.id ORDER BY r.id DESC LIMIT 1), \
     datetime(s.restocked_at, 'localtime'), datetime(s.disposed_at, 'localtime') \
     FROM trolley_stock s JOIN trolley_items i ON i.id = s.trolley_item_id \
     LEFT JOIN pharmacy_items p ON p.id = s.source_pharmacy_item_id";

fn batch_mapper(today: NaiveDate) -> impl Fn(&Row<'_>) -> rusqlite::Result<TrolleyBatch> {
    move |row| {
        let expiry_on: String = row.get(4)?;
        let days_to_expiry = NaiveDate::parse_from_str(&expiry_on, "%Y-%m-%d")
            .map(|expiry| (expiry - today).num_days())
            .unwrap_or(i64::MIN / 2);
        Ok(TrolleyBatch {
            id: row.get(0)?,
            trolley_item_id: row.get(1)?,
            item_name: row.get(2)?,
            batch_no: row.get(3)?,
            expiry_on,
            qty: row.get(5)?,
            source_pharmacy_item_id: row.get(6)?,
            source_pharmacy_item_name: row.get(7)?,
            source_pharmacy_batch_no: row.get(8)?,
            restocked_at: row.get(9)?,
            disposed_at: row.get(10)?,
            expired: days_to_expiry < 0,
            days_to_expiry,
        })
    }
}

/// Batches with stock, oldest expiry first (FEFO). `item_id` narrows to one item.
pub fn list_batches(
    connection: &Connection,
    today: NaiveDate,
    item_id: Option<i64>,
) -> Result<Vec<TrolleyBatch>, AppError> {
    let sql = format!(
        "{BATCH_SELECT} WHERE s.qty > 0 AND (?1 IS NULL OR s.trolley_item_id = ?1) \
         ORDER BY s.expiry_on, s.id"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![item_id], batch_mapper(today))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_batch(
    connection: &Connection,
    today: NaiveDate,
    id: i64,
) -> Result<Option<TrolleyBatch>, AppError> {
    let sql = format!("{BATCH_SELECT} WHERE s.id = ?1");
    Ok(connection
        .query_row(&sql, params![id], batch_mapper(today))
        .optional()?)
}

pub fn find_batch_by_no(
    connection: &Connection,
    item_id: i64,
    batch_no: &str,
) -> Result<Option<(i64, String)>, AppError> {
    Ok(connection
        .query_row(
            "SELECT id, expiry_on FROM trolley_stock WHERE trolley_item_id = ?1 AND batch_no = ?2",
            params![item_id, batch_no],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}
