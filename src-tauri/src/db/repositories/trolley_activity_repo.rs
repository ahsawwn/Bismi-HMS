//! Trolley reads that join other tables: the activity log, restock sources
//! from the main pharmacy and the visits a consumption can be billed to.

use rusqlite::{params, Connection, Row};

use crate::errors::AppError;
use crate::models::trolley::{TrolleyActivity, TrolleySource, TrolleyVisitOption};

/// Restocks and consumptions as one stream, timestamps in local time.
/// `?1`/`?2` bound the local date (either may be NULL), `?3` caps the rows.
/// Stamps have one-second precision; within a second, use sorts after restock.
const ACTIVITY_SQL: &str = "SELECT * FROM ( \
     SELECT 'r' || r.id AS key, 'restock' AS action, datetime(r.restocked_at, 'localtime') AS at, \
       u.display_name, s.trolley_item_id, i.name, s.batch_no, s.expiry_on, r.qty, \
       NULL, NULL, NULL, r.notes, p.name, r.from_pharmacy_batch_no, r.id AS row_id \
     FROM trolley_restocks r \
     JOIN trolley_stock s ON s.id = r.trolley_stock_id \
     JOIN trolley_items i ON i.id = s.trolley_item_id \
     LEFT JOIN pharmacy_items p ON p.id = r.from_pharmacy_item_id \
     LEFT JOIN users u ON u.id = r.restocked_by \
     UNION ALL \
     SELECT 'c' || c.id, CASE WHEN c.reason = 'expired-disposal' THEN 'dispose' ELSE 'consume' END, \
       datetime(c.consumed_at, 'localtime'), u.display_name, s.trolley_item_id, i.name, s.batch_no, \
       s.expiry_on, c.qty, c.visit_id, COALESCE(v.patient_name, c.patient_name), c.reason, \
       c.notes, p.name, \
       (SELECT r2.from_pharmacy_batch_no FROM trolley_restocks r2 \
        WHERE r2.trolley_stock_id = s.id ORDER BY r2.id DESC LIMIT 1), c.id \
     FROM trolley_consumption c \
     JOIN trolley_stock s ON s.id = c.trolley_stock_id \
     JOIN trolley_items i ON i.id = s.trolley_item_id \
     LEFT JOIN visits v ON v.id = c.visit_id \
     LEFT JOIN pharmacy_items p ON p.id = s.source_pharmacy_item_id \
     LEFT JOIN users u ON u.id = c.consumed_by \
   ) \
   WHERE (?1 IS NULL OR date(at) >= ?1) AND (?2 IS NULL OR date(at) <= ?2) \
   ORDER BY at DESC, CASE action WHEN 'restock' THEN 0 ELSE 1 END DESC, row_id DESC LIMIT ?3";

fn map_activity(row: &Row<'_>) -> rusqlite::Result<TrolleyActivity> {
    Ok(TrolleyActivity {
        key: row.get(0)?,
        action: row.get(1)?,
        at: row.get(2)?,
        user_name: row.get(3)?,
        trolley_item_id: row.get(4)?,
        item_name: row.get(5)?,
        batch_no: row.get(6)?,
        expiry_on: row.get(7)?,
        qty: row.get(8)?,
        visit_id: row.get(9)?,
        patient_name: row.get(10)?,
        reason: row.get(11)?,
        notes: row.get(12)?,
        source_pharmacy_item_name: row.get(13)?,
        source_pharmacy_batch_no: row.get(14)?,
    })
}

pub fn activity(
    connection: &Connection,
    date_from: Option<&str>,
    date_to: Option<&str>,
    limit: i64,
) -> Result<Vec<TrolleyActivity>, AppError> {
    let mut statement = connection.prepare(ACTIVITY_SQL)?;
    let rows = statement.query_map(params![date_from, date_to, limit], map_activity)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Active main-pharmacy items with stock. Prices are left out on purpose.
pub fn sources(connection: &Connection) -> Result<Vec<TrolleySource>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, name, strength, unit, stock_qty, batch_no, expiry_on FROM pharmacy_items \
         WHERE active = 1 AND stock_qty > 0 ORDER BY name COLLATE NOCASE",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(TrolleySource {
            id: row.get(0)?,
            name: row.get(1)?,
            strength: row.get(2)?,
            unit: row.get(3)?,
            stock_qty: row.get(4)?,
            batch_no: row.get(5)?,
            expiry_on: row.get(6)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn visit_options(connection: &Connection) -> Result<Vec<TrolleyVisitOption>, AppError> {
    let mut statement = connection.prepare(
        "SELECT v.id, v.patient_name, v.patient_phone, datetime(v.created_at, 'localtime') \
         FROM visits v JOIN shifts s ON s.id = v.shift_id \
         WHERE v.status = 'open' AND s.closed_at IS NULL ORDER BY v.id DESC LIMIT 300",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(TrolleyVisitOption {
            visit_id: row.get(0)?,
            patient_name: row.get(1)?,
            patient_phone: row.get(2)?,
            created_at: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Current sale price of a main-pharmacy item, used to bill a visit.
pub fn sale_price(connection: &Connection, pharmacy_item_id: i64) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT sale_price_paise FROM pharmacy_items WHERE id = ?1",
        params![pharmacy_item_id],
        |row| row.get(0),
    )?)
}
