//! Emergency trolley par list with stock summed across batches. Batch reads
//! are in `trolley_batch_repo`, writes in `trolley_stock_repo`.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::trolley::{SaveTrolleyItem, TrolleyItem};

/// `?1` is today (YYYY-MM-DD): batches expiring before it are expired.
const ITEM_SELECT: &str = "SELECT i.id, i.name, i.generic_name, i.form, i.strength, i.unit, \
     i.min_qty, i.max_qty, i.active, i.created_at, \
     COALESCE(SUM(s.qty), 0), \
     COALESCE(SUM(CASE WHEN s.expiry_on >= ?1 THEN s.qty ELSE 0 END), 0), \
     MIN(s.expiry_on) \
     FROM trolley_items i \
     LEFT JOIN trolley_stock s ON s.trolley_item_id = i.id AND s.qty > 0";

fn map_item(row: &Row<'_>) -> rusqlite::Result<TrolleyItem> {
    let min_qty: i64 = row.get(6)?;
    let total_qty: i64 = row.get(10)?;
    let usable_qty: i64 = row.get(11)?;
    Ok(TrolleyItem {
        id: row.get(0)?,
        name: row.get(1)?,
        generic_name: row.get(2)?,
        form: row.get(3)?,
        strength: row.get(4)?,
        unit: row.get(5)?,
        min_qty,
        max_qty: row.get(7)?,
        active: row.get::<_, i64>(8)? != 0,
        created_at: row.get(9)?,
        total_qty,
        usable_qty,
        expired_qty: total_qty - usable_qty,
        lowest_expiry: row.get(12)?,
        needs_restock: usable_qty < min_qty,
    })
}

pub fn list_items(
    connection: &Connection,
    today: &str,
    include_inactive: bool,
) -> Result<Vec<TrolleyItem>, AppError> {
    let sql = format!(
        "{ITEM_SELECT} WHERE (?2 OR i.active = 1) GROUP BY i.id ORDER BY i.name COLLATE NOCASE"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![today, include_inactive], map_item)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_item(
    connection: &Connection,
    today: &str,
    id: i64,
) -> Result<Option<TrolleyItem>, AppError> {
    let sql = format!("{ITEM_SELECT} WHERE i.id = ?2 GROUP BY i.id");
    Ok(connection
        .query_row(&sql, params![today, id], map_item)
        .optional()?)
}

pub fn name_taken(connection: &Connection, name: &str, except: i64) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM trolley_items WHERE name = ?1 COLLATE NOCASE AND id <> ?2)",
        params![name, except],
        |row| row.get(0),
    )?)
}

pub fn insert_item(connection: &Connection, input: &SaveTrolleyItem) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO trolley_items (name, generic_name, form, strength, unit, min_qty, max_qty, active) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            input.name,
            input.generic_name,
            input.form,
            input.strength,
            input.unit,
            input.min_qty,
            input.max_qty,
            input.active
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn update_item(
    connection: &Connection,
    id: i64,
    input: &SaveTrolleyItem,
) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE trolley_items SET name = ?2, generic_name = ?3, form = ?4, strength = ?5, \
         unit = ?6, min_qty = ?7, max_qty = ?8, active = ?9 WHERE id = ?1",
        params![
            id,
            input.name,
            input.generic_name,
            input.form,
            input.strength,
            input.unit,
            input.min_qty,
            input.max_qty,
            input.active
        ],
    )? == 1)
}
