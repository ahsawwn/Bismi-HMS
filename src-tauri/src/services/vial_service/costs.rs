//! What the external lab charges the hospital per referral test (migration 052).
//! Hospital cost, not the patient's price: admin edits it; the desk sees the
//! expected total of a dispatch when it books the bill. Never on a lab DTO.

use std::path::Path;

use rusqlite::{params, Connection};
use serde::Serialize;

use crate::db;
use crate::errors::AppError;
use crate::models::user::SessionUser;
use crate::services::audit_service;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalCost {
    pub lab_test_id: i64,
    pub code: Option<String>,
    pub name: String,
    pub external_cost_paise: i64,
}

/// Referral (lab-only) tests and any test that already has a cost.
pub fn list(db_path: &Path) -> Result<Vec<ExternalCost>, AppError> {
    let connection = db::open(db_path)?;
    let mut statement = connection.prepare(
        "SELECT id, code, name, external_cost_paise FROM lab_tests \
         WHERE visibility = 'lab_only' OR external_cost_paise > 0 ORDER BY name COLLATE NOCASE",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(ExternalCost {
            lab_test_id: row.get(0)?,
            code: row.get(1)?,
            name: row.get(2)?,
            external_cost_paise: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn set(db_path: &Path, actor: &SessionUser, lab_test_id: i64, cost_paise: i64) -> Result<(), AppError> {
    if !(0..=100_000_000).contains(&cost_paise) {
        return Err(AppError::Validation("external cost must be 0 or more".into()));
    }
    let mut connection = db::open(db_path)?;
    let tx = connection.transaction()?;
    let changed = tx.execute(
        "UPDATE lab_tests SET external_cost_paise = ?2 WHERE id = ?1",
        params![lab_test_id, cost_paise],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("lab test {lab_test_id}")));
    }
    let summary = format!("external cost {cost_paise} paisa");
    audit_service::record_in(&tx, "lab.test.external_cost", "lab_test", Some(&lab_test_id.to_string()), &summary, Some(&actor.username))?;
    tx.commit()?;
    Ok(())
}

/// Sum of the external costs of every referral test a dispatch carries.
pub fn expected_for_dispatch(connection: &Connection, dispatch_id: i64) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COALESCE(SUM(t.external_cost_paise), 0) FROM lab_order_items i \
         JOIN lab_tests t ON t.id = i.lab_test_id JOIN lab_orders o ON o.id = i.lab_order_id \
         WHERE o.is_referral = 1 AND i.id IN (SELECT a.lab_order_item_id FROM test_vial_assignments a \
           JOIN external_dispatch_vials dv ON dv.visit_vial_id = a.visit_vial_id WHERE dv.dispatch_id = ?1)",
        params![dispatch_id],
        |row| row.get(0),
    )?)
}
