//! External lab dispatches: batches of referral tubes handed to the external lab.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::vial::{DispatchVial, ExternalDispatch};

const SELECT: &str = "SELECT d.id, d.lab_name, d.status, d.dispatched_at, u.display_name, d.notes, \
     d.received_at, d.receipt_number, d.cost_paise, d.expense_id \
     FROM external_lab_dispatches d LEFT JOIN users u ON u.id = d.dispatched_by";

fn map_row(row: &Row<'_>) -> rusqlite::Result<ExternalDispatch> {
    Ok(ExternalDispatch {
        id: row.get(0)?,
        lab_name: row.get(1)?,
        status: row.get(2)?,
        dispatched_at: row.get(3)?,
        dispatched_by_name: row.get(4)?,
        notes: row.get(5)?,
        received_at: row.get(6)?,
        receipt_number: row.get(7)?,
        cost_paise: row.get(8)?,
        expected_cost_paise: None,
        paid: row.get::<_, Option<i64>>(9)?.is_some(),
        vials: Vec::new(),
    })
}

fn vials(connection: &Connection, dispatch_id: i64) -> Result<Vec<DispatchVial>, AppError> {
    let mut statement = connection.prepare(
        "SELECT v.id, v.visit_id, v.barcode, vt.name, COALESCE(p.name, vis.patient_name), \
         (SELECT GROUP_CONCAT(t.name, char(31)) FROM test_vial_assignments a \
            JOIN lab_order_items i ON i.id = a.lab_order_item_id JOIN lab_tests t ON t.id = i.lab_test_id \
            WHERE a.visit_vial_id = v.id) \
         FROM external_dispatch_vials dv JOIN visit_vials v ON v.id = dv.visit_vial_id \
         JOIN vial_types vt ON vt.id = v.vial_type_id JOIN visits vis ON vis.id = v.visit_id \
         LEFT JOIN patients p ON p.id = vis.patient_id WHERE dv.dispatch_id = ?1 ORDER BY v.id",
    )?;
    let rows = statement.query_map(params![dispatch_id], |row| {
        let names: Option<String> = row.get(5)?;
        Ok(DispatchVial {
            visit_vial_id: row.get(0)?,
            visit_id: row.get(1)?,
            barcode: row.get(2)?,
            vial_type_name: row.get(3)?,
            patient_name: row.get(4)?,
            test_names: names.map(|text| text.split('\u{1f}').map(str::to_owned).collect()).unwrap_or_default(),
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn with_vials(connection: &Connection, mut dispatch: ExternalDispatch) -> Result<ExternalDispatch, AppError> {
    dispatch.vials = vials(connection, dispatch.id)?;
    dispatch.expected_cost_paise =
        Some(crate::services::vial_service::costs::expected_for_dispatch(connection, dispatch.id)?);
    Ok(dispatch)
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<ExternalDispatch>, AppError> {
    let sql = format!("{SELECT} WHERE d.id = ?1");
    match connection.query_row(&sql, params![id], map_row).optional()? {
        Some(dispatch) => Ok(Some(with_vials(connection, dispatch)?)),
        None => Ok(None),
    }
}

/// Newest first; `status` blank lists every dispatch of the last 60 days.
pub fn list(connection: &Connection, status: Option<&str>) -> Result<Vec<ExternalDispatch>, AppError> {
    let sql = format!(
        "{SELECT} WHERE (?1 IS NULL OR d.status = ?1) \
         AND (?1 IS NOT NULL OR d.dispatched_at >= datetime('now', '-60 days')) ORDER BY d.id DESC LIMIT 200"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![status], map_row)?.collect::<Result<Vec<_>, _>>()?;
    rows.into_iter().map(|dispatch| with_vials(connection, dispatch)).collect()
}

pub fn insert(connection: &Connection, lab_name: &str, user_id: i64, notes: Option<&str>) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO external_lab_dispatches (lab_name, dispatched_by, notes) VALUES (?1, ?2, ?3)",
        params![lab_name, user_id, notes],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn add_vial(connection: &Connection, dispatch_id: i64, vial_id: i64) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO external_dispatch_vials (dispatch_id, visit_vial_id) VALUES (?1, ?2)",
        params![dispatch_id, vial_id],
    )?;
    Ok(())
}

/// dispatched → received or cancelled (compare-and-set).
pub fn finish(connection: &Connection, id: i64, to: &str, user_id: i64) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE external_lab_dispatches SET status = ?2, \
         received_at = CASE WHEN ?2 = 'received' THEN datetime('now') END, \
         received_by = CASE WHEN ?2 = 'received' THEN ?3 END \
         WHERE id = ?1 AND status = 'dispatched'",
        params![id, to, user_id],
    )? > 0)
}

/// Frees a cancelled dispatch's tubes so they can travel in another one.
pub fn release_vials(connection: &Connection, dispatch_id: i64) -> Result<Vec<i64>, AppError> {
    let mut statement =
        connection.prepare("SELECT visit_vial_id FROM external_dispatch_vials WHERE dispatch_id = ?1")?;
    let ids = statement.query_map(params![dispatch_id], |row| row.get(0))?.collect::<Result<Vec<i64>, _>>()?;
    connection.execute("DELETE FROM external_dispatch_vials WHERE dispatch_id = ?1", params![dispatch_id])?;
    Ok(ids)
}

/// Stamps the cost once (`expense_id IS NULL`); false when already paid.
pub fn set_payment(
    connection: &Connection,
    id: i64,
    cost_paise: i64,
    receipt: Option<&str>,
    user_id: i64,
    expense_id: i64,
) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE external_lab_dispatches SET cost_paise = ?2, receipt_number = ?3, paid_by = ?4, expense_id = ?5 \
         WHERE id = ?1 AND expense_id IS NULL AND status <> 'cancelled'",
        params![id, cost_paise, receipt, user_id, expense_id],
    )? > 0)
}
