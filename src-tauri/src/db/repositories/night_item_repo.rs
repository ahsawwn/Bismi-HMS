//! The night list and its link to main-pharmacy items. Stock figures are the
//! open cycle's (zero when no cycle is open).

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::night_pharmacy::{NightCandidate, NightItem, SaveNightItem};

const ITEM_SQL: &str = "SELECT n.id, n.pharmacy_item_id, p.name, p.stock_qty, p.batch_no, \
       p.expiry_on, n.name, n.generic_name, n.form, n.strength, n.unit, n.reorder_par, \
       n.max_par, n.sale_price_paise, n.active, \
       COALESCE(SUM(s.qty_received), 0), COALESCE(SUM(s.qty_remaining), 0), \
       COALESCE(SUM(CASE WHEN s.expiry_on < ?1 THEN s.qty_remaining ELSE 0 END), 0) \
     FROM night_pharmacy_items n \
     JOIN pharmacy_items p ON p.id = n.pharmacy_item_id \
     LEFT JOIN night_pharmacy_stock s ON s.night_item_id = n.id \
       AND s.cycle_id = (SELECT id FROM night_pharmacy_cycles WHERE status = 'open') ";

fn map_item(row: &Row<'_>) -> rusqlite::Result<NightItem> {
    let on_hand: i64 = row.get(16)?;
    let expired: i64 = row.get(17)?;
    Ok(NightItem {
        id: row.get(0)?,
        pharmacy_item_id: row.get(1)?,
        pharmacy_item_name: row.get(2)?,
        main_stock_qty: row.get(3)?,
        main_batch_no: row.get(4)?,
        main_expiry_on: row.get(5)?,
        name: row.get(6)?,
        generic_name: row.get(7)?,
        form: row.get(8)?,
        strength: row.get(9)?,
        unit: row.get(10)?,
        reorder_par: row.get(11)?,
        max_par: row.get(12)?,
        sale_price_paise: row.get(13)?,
        active: row.get(14)?,
        received_qty: row.get(15)?,
        on_hand: on_hand - expired,
        expired_qty: expired,
    })
}

/// `today` (YYYY-MM-DD) decides which open-cycle units count as expired.
pub fn list(
    connection: &Connection,
    today: &str,
    active_only: bool,
) -> Result<Vec<NightItem>, AppError> {
    let sql = format!(
        "{ITEM_SQL} WHERE (?2 = 0 OR n.active = 1) GROUP BY n.id ORDER BY n.name COLLATE NOCASE"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![today, active_only], map_item)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn find(connection: &Connection, today: &str, id: i64) -> Result<Option<NightItem>, AppError> {
    let sql = format!("{ITEM_SQL} WHERE n.id = ?2 GROUP BY n.id");
    Ok(connection
        .query_row(&sql, params![today, id], map_item)
        .optional()?)
}

pub fn insert(connection: &Connection, input: &SaveNightItem) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO night_pharmacy_items (pharmacy_item_id, name, generic_name, form, strength, \
         unit, reorder_par, max_par, sale_price_paise, active) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            input.pharmacy_item_id,
            input.name,
            input.generic_name,
            input.form,
            input.strength,
            input.unit,
            input.reorder_par,
            input.max_par,
            input.sale_price_paise,
            input.active
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn update(connection: &Connection, id: i64, input: &SaveNightItem) -> Result<(), AppError> {
    connection.execute(
        "UPDATE night_pharmacy_items SET pharmacy_item_id = ?2, name = ?3, generic_name = ?4, \
         form = ?5, strength = ?6, unit = ?7, reorder_par = ?8, max_par = ?9, \
         sale_price_paise = ?10, active = ?11 WHERE id = ?1",
        params![
            id,
            input.pharmacy_item_id,
            input.name,
            input.generic_name,
            input.form,
            input.strength,
            input.unit,
            input.reorder_par,
            input.max_par,
            input.sale_price_paise,
            input.active
        ],
    )?;
    Ok(())
}

/// Another night item already using this name or this main-pharmacy item.
pub fn conflict(
    connection: &Connection,
    except_id: i64,
    name: &str,
    pharmacy_item_id: i64,
) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT name FROM night_pharmacy_items WHERE id <> ?1 \
             AND (name = ?2 COLLATE NOCASE OR pharmacy_item_id = ?3) LIMIT 1",
            params![except_id, name, pharmacy_item_id],
            |row| row.get(0),
        )
        .optional()?)
}

/// Active main items not on the night list, best sellers of the last 30 days first.
pub fn candidates(connection: &Connection) -> Result<Vec<NightCandidate>, AppError> {
    let mut statement = connection.prepare(
        "SELECT p.id, p.name, p.form, p.strength, p.unit, p.stock_qty, p.sale_price_paise, \
           COALESCE((SELECT -SUM(m.qty_change) FROM pharmacy_movements m WHERE m.item_id = p.id \
             AND m.kind = 'sale' AND m.created_at >= datetime('now', '-30 days')), 0) AS sold \
         FROM pharmacy_items p WHERE p.active = 1 \
           AND NOT EXISTS (SELECT 1 FROM night_pharmacy_items n WHERE n.pharmacy_item_id = p.id) \
         ORDER BY sold DESC, p.name COLLATE NOCASE",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(NightCandidate {
            pharmacy_item_id: row.get(0)?,
            name: row.get(1)?,
            form: row.get(2)?,
            strength: row.get(3)?,
            unit: row.get(4)?,
            stock_qty: row.get(5)?,
            sale_price_paise: row.get(6)?,
            sold_30d: row.get(7)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
