//! Tubes collected per visit (`visit_vials`) and the tests each one serves.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::vial::VisitVial;

/// An ordered test that still needs a sample: live order, not refused, not calculated.
pub struct LiveItem {
    pub item_id: i64,
    pub lab_test_id: i64,
    pub test_name: String,
    pub referral: bool,
}

pub fn live_items(connection: &Connection, visit_id: i64) -> Result<Vec<LiveItem>, AppError> {
    let mut statement = connection.prepare(
        "SELECT i.id, i.lab_test_id, t.name, o.is_referral FROM lab_order_items i \
         JOIN lab_orders o ON o.id = i.lab_order_id JOIN lab_tests t ON t.id = i.lab_test_id \
         WHERE o.visit_id = ?1 AND o.status <> 'cancelled' AND i.refused_at IS NULL \
           AND i.auto_computed = 0 ORDER BY i.id",
    )?;
    let rows = statement.query_map(params![visit_id], |row| {
        Ok(LiveItem {
            item_id: row.get(0)?,
            lab_test_id: row.get(1)?,
            test_name: row.get(2)?,
            referral: row.get::<_, i64>(3)? != 0,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

const SELECT: &str = "SELECT v.id, v.visit_id, v.vial_type_id, vt.name, vt.cap_color, v.barcode, \
     v.volume_ml, v.collected_at, u.display_name, v.status, v.rejection_reason, \
     COALESCE(MAX(o.is_referral), 0), GROUP_CONCAT(i.id, char(31)), GROUP_CONCAT(t.name, char(31)) \
     FROM visit_vials v JOIN vial_types vt ON vt.id = v.vial_type_id \
     LEFT JOIN users u ON u.id = v.collected_by \
     LEFT JOIN test_vial_assignments a ON a.visit_vial_id = v.id \
     LEFT JOIN lab_order_items i ON i.id = a.lab_order_item_id \
     LEFT JOIN lab_orders o ON o.id = i.lab_order_id \
     LEFT JOIN lab_tests t ON t.id = i.lab_test_id";

fn split(value: Option<String>) -> Vec<String> {
    value.map(|text| text.split('\u{1f}').map(str::to_owned).collect()).unwrap_or_default()
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<VisitVial> {
    Ok(VisitVial {
        id: row.get(0)?,
        visit_id: row.get(1)?,
        vial_type_id: row.get(2)?,
        vial_type_name: row.get(3)?,
        cap_color: row.get(4)?,
        barcode: row.get(5)?,
        volume_ml: row.get(6)?,
        collected_at: row.get(7)?,
        collected_by_name: row.get(8)?,
        status: row.get(9)?,
        rejection_reason: row.get(10)?,
        referral: row.get::<_, i64>(11)? != 0,
        lab_order_item_ids: split(row.get(12)?).iter().filter_map(|id| id.parse().ok()).collect(),
        test_names: split(row.get(13)?),
    })
}

fn query(connection: &Connection, filter: &str, value: i64) -> Result<Vec<VisitVial>, AppError> {
    let sql = format!("{SELECT} WHERE {filter} GROUP BY v.id ORDER BY v.id");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![value], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn for_visit(connection: &Connection, visit_id: i64) -> Result<Vec<VisitVial>, AppError> {
    query(connection, "v.visit_id = ?1", visit_id)
}

/// Tubes serving any test of one lab order.
pub fn for_order(connection: &Connection, lab_order_id: i64) -> Result<Vec<VisitVial>, AppError> {
    query(
        connection,
        "v.id IN (SELECT a2.visit_vial_id FROM test_vial_assignments a2 \
         JOIN lab_order_items i2 ON i2.id = a2.lab_order_item_id WHERE i2.lab_order_id = ?1)",
        lab_order_id,
    )
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<VisitVial>, AppError> {
    Ok(query(connection, "v.id = ?1", id)?.into_iter().next())
}

/// Collected referral tubes not yet in any dispatch, oldest first.
pub fn awaiting_dispatch(connection: &Connection) -> Result<Vec<VisitVial>, AppError> {
    query(
        connection,
        "v.status = 'collected' AND ?1 = ?1 AND v.id NOT IN (SELECT visit_vial_id FROM external_dispatch_vials) \
         AND EXISTS (SELECT 1 FROM test_vial_assignments a3 JOIN lab_order_items i3 ON i3.id = a3.lab_order_item_id \
         JOIN lab_orders o3 ON o3.id = i3.lab_order_id WHERE a3.visit_vial_id = v.id AND o3.is_referral = 1)",
        0,
    )
}

pub fn barcode_owner(connection: &Connection, barcode: &str) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row("SELECT visit_id FROM visit_vials WHERE barcode = ?1", params![barcode], |row| row.get(0))
        .optional()?)
}

pub fn insert(
    connection: &Connection,
    visit_id: i64,
    vial_type_id: i64,
    barcode: &str,
    volume_ml: Option<f64>,
    user_id: i64,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO visit_vials (visit_id, vial_type_id, barcode, volume_ml, collected_by) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![visit_id, vial_type_id, barcode, volume_ml, user_id],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn assign(connection: &Connection, item_id: i64, vial_id: i64) -> Result<(), AppError> {
    connection.execute(
        "INSERT OR IGNORE INTO test_vial_assignments (lab_order_item_id, visit_vial_id) VALUES (?1, ?2)",
        params![item_id, vial_id],
    )?;
    Ok(())
}

/// Compare-and-set on status; false when the tube was not in `from`.
pub fn set_status(connection: &Connection, id: i64, from: &str, to: &str, reason: Option<&str>) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE visit_vials SET status = ?3, rejection_reason = COALESCE(?4, rejection_reason) \
         WHERE id = ?1 AND status = ?2",
        params![id, from, to, reason],
    )? > 0)
}
