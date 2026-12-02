//! Night batches and movements. Every decrement carries its own
//! `qty_remaining >= n` guard so two people taking the last unit cannot both succeed.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::night_pharmacy::NightBatch;

const BATCH_SQL: &str = "SELECT s.id, s.cycle_id, s.night_item_id, n.name, s.batch_no, \
       s.expiry_on, s.qty_received, s.qty_remaining, s.returned_qty, s.discarded_qty, \
       s.source_pharmacy_item_id, s.received_at, s.expiry_on < ?1 \
     FROM night_pharmacy_stock s JOIN night_pharmacy_items n ON n.id = s.night_item_id ";

fn map_batch(row: &Row<'_>) -> rusqlite::Result<NightBatch> {
    Ok(NightBatch {
        id: row.get(0)?,
        cycle_id: row.get(1)?,
        night_item_id: row.get(2)?,
        item_name: row.get(3)?,
        batch_no: row.get(4)?,
        expiry_on: row.get(5)?,
        qty_received: row.get(6)?,
        qty_remaining: row.get(7)?,
        returned_qty: row.get(8)?,
        discarded_qty: row.get(9)?,
        source_pharmacy_item_id: row.get(10)?,
        received_at: row.get(11)?,
        expired: row.get(12)?,
    })
}

/// A cycle's batches, optionally one item's, oldest expiry first (FEFO).
pub fn list(
    connection: &Connection,
    today: &str,
    cycle_id: i64,
    item_id: Option<i64>,
) -> Result<Vec<NightBatch>, AppError> {
    let sql = format!(
        "{BATCH_SQL} WHERE s.cycle_id = ?2 AND (?3 IS NULL OR s.night_item_id = ?3) \
         ORDER BY s.expiry_on, s.id"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![today, cycle_id, item_id], map_batch)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn find(connection: &Connection, today: &str, id: i64) -> Result<Option<NightBatch>, AppError> {
    let sql = format!("{BATCH_SQL} WHERE s.id = ?2");
    Ok(connection
        .query_row(&sql, params![today, id], map_batch)
        .optional()?)
}

/// Current units of an item in any batch still holding stock.
pub fn remaining_for_item(connection: &Connection, item_id: i64) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COALESCE(SUM(qty_remaining), 0) FROM night_pharmacy_stock WHERE night_item_id = ?1",
        params![item_id],
        |row| row.get(0),
    )?)
}

pub struct NewBatch<'a> {
    pub cycle_id: i64,
    pub item_id: i64,
    pub batch_no: &'a str,
    pub expiry_on: &'a str,
    pub qty: i64,
    pub source_pharmacy_item_id: i64,
    pub received_at: &'a str,
}

pub fn insert_batch(connection: &Connection, batch: &NewBatch<'_>) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO night_pharmacy_stock (cycle_id, night_item_id, batch_no, expiry_on, \
         qty_received, qty_remaining, source_pharmacy_item_id, received_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, ?7)",
        params![
            batch.cycle_id,
            batch.item_id,
            batch.batch_no,
            batch.expiry_on,
            batch.qty,
            batch.source_pharmacy_item_id,
            batch.received_at
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

/// Takes `qty` out of a batch; `column` records where it went
/// (`None` = dispensed, else `returned_qty` / `discarded_qty`).
pub fn take(
    connection: &Connection,
    stock_id: i64,
    qty: i64,
    column: Option<&str>,
) -> Result<(), AppError> {
    let extra = match column {
        Some("returned_qty") => ", returned_qty = returned_qty + ?2",
        Some("discarded_qty") => ", discarded_qty = discarded_qty + ?2",
        _ => "",
    };
    let sql = format!(
        "UPDATE night_pharmacy_stock SET qty_remaining = qty_remaining - ?2{extra} \
         WHERE id = ?1 AND qty_remaining >= ?2"
    );
    if connection.execute(&sql, params![stock_id, qty])? == 0 {
        return Err(AppError::Domain {
            code: "INSUFFICIENT_STOCK",
            message: "Not enough stock left in this night batch".into(),
        });
    }
    Ok(())
}

pub struct NewMovement<'a> {
    pub cycle_id: i64,
    pub item_id: i64,
    pub stock_id: Option<i64>,
    pub kind: &'a str,
    pub qty: i64,
    pub unit_price_paise: i64,
    pub visit_id: Option<i64>,
    pub visit_charge_id: Option<i64>,
    pub income_id: Option<i64>,
    pub patient_name: Option<&'a str>,
    pub payment_method: Option<&'a str>,
    pub pharmacy_movement_id: Option<i64>,
    pub notes: Option<&'a str>,
    pub created_at: &'a str,
    pub user_id: Option<i64>,
}

pub fn insert_movement(connection: &Connection, m: &NewMovement<'_>) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO night_pharmacy_movements (cycle_id, night_item_id, night_stock_id, kind, \
         qty, unit_price_paise, total_paise, visit_id, visit_charge_id, income_id, patient_name, \
         payment_method, pharmacy_movement_id, notes, created_at, created_by) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        params![
            m.cycle_id,
            m.item_id,
            m.stock_id,
            m.kind,
            m.qty,
            m.unit_price_paise,
            m.qty * m.unit_price_paise,
            m.visit_id,
            m.visit_charge_id,
            m.income_id,
            m.patient_name,
            m.payment_method,
            m.pharmacy_movement_id,
            m.notes,
            m.created_at,
            m.user_id
        ],
    )?;
    Ok(connection.last_insert_rowid())
}
