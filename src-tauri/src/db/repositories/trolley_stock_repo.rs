//! Trolley stock writes. Every decrement carries its own `qty >= n` guard so
//! two staff taking the last ampoule cannot both succeed.

use rusqlite::{params, Connection};

use crate::errors::AppError;

pub fn insert_batch(
    connection: &Connection,
    item_id: i64,
    batch_no: &str,
    expiry_on: &str,
    qty: i64,
    source_pharmacy_item_id: i64,
    user_id: Option<i64>,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO trolley_stock \
         (trolley_item_id, batch_no, expiry_on, qty, source_pharmacy_item_id, restocked_by) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            item_id,
            batch_no,
            expiry_on,
            qty,
            source_pharmacy_item_id,
            user_id
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn add_to_batch(
    connection: &Connection,
    stock_id: i64,
    qty: i64,
    source_pharmacy_item_id: i64,
    user_id: Option<i64>,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE trolley_stock SET qty = qty + ?2, source_pharmacy_item_id = ?3, \
         restocked_by = ?4, restocked_at = datetime('now') WHERE id = ?1",
        params![stock_id, qty, source_pharmacy_item_id, user_id],
    )?;
    Ok(())
}

pub fn take_from_batch(connection: &Connection, stock_id: i64, qty: i64) -> Result<(), AppError> {
    let updated = connection.execute(
        "UPDATE trolley_stock SET qty = qty - ?2 WHERE id = ?1 AND qty >= ?2",
        params![stock_id, qty],
    )?;
    if updated == 0 {
        return Err(AppError::Domain {
            code: "INSUFFICIENT_STOCK",
            message: "Not enough stock in this trolley batch".into(),
        });
    }
    Ok(())
}

pub fn mark_disposed(
    connection: &Connection,
    stock_id: i64,
    user_id: Option<i64>,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE trolley_stock SET disposed_at = datetime('now'), disposed_by = ?2 WHERE id = ?1",
        params![stock_id, user_id],
    )?;
    Ok(())
}

pub struct NewRestock<'a> {
    pub stock_id: i64,
    pub qty: i64,
    pub pharmacy_item_id: i64,
    pub pharmacy_batch_no: Option<&'a str>,
    pub pharmacy_movement_id: i64,
    pub user_id: Option<i64>,
    pub notes: Option<&'a str>,
}

pub fn insert_restock(connection: &Connection, restock: &NewRestock<'_>) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO trolley_restocks (trolley_stock_id, qty, from_pharmacy_item_id, \
         from_pharmacy_batch_no, pharmacy_movement_id, restocked_by, notes) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            restock.stock_id,
            restock.qty,
            restock.pharmacy_item_id,
            restock.pharmacy_batch_no,
            restock.pharmacy_movement_id,
            restock.user_id,
            restock.notes
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

pub struct NewConsumption<'a> {
    pub stock_id: i64,
    pub visit_id: Option<i64>,
    pub patient_name: Option<&'a str>,
    pub qty: i64,
    pub user_id: Option<i64>,
    pub reason: &'a str,
    pub notes: Option<&'a str>,
    pub visit_charge_id: Option<i64>,
}

pub fn insert_consumption(
    connection: &Connection,
    consumption: &NewConsumption<'_>,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO trolley_consumption (trolley_stock_id, visit_id, patient_name, qty, \
         consumed_by, reason, notes, visit_charge_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            consumption.stock_id,
            consumption.visit_id,
            consumption.patient_name,
            consumption.qty,
            consumption.user_id,
            consumption.reason,
            consumption.notes,
            consumption.visit_charge_id
        ],
    )?;
    Ok(connection.last_insert_rowid())
}
