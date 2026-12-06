//! Doctor's orders on the ward: read-only medicines and labs, plus the one
//! thing a nurse may change — an IV order's ordered → running → completed.

use std::path::Path;

use crate::db::{
    self,
    repositories::{iv_repo, nursing_orders_repo, nursing_repo},
};
use crate::errors::AppError;
use crate::models::iv::IvRecording;
use crate::models::nursing::AdmissionOrders;
use crate::models::user::SessionUser;
use crate::services::audit_service;

use super::scope;

fn visit_of(connection: &rusqlite::Connection, admission_id: i64) -> Result<Option<i64>, AppError> {
    Ok(nursing_repo::detail(connection, admission_id)?.and_then(|detail| detail.visit_id))
}

/// IV orders on the admission's visit, cancelled ones left out.
pub fn list_active_iv_orders(
    db_path: &Path,
    actor: &SessionUser,
    admission_id: i64,
) -> Result<Vec<IvRecording>, AppError> {
    let connection = db::open(db_path)?;
    scope::ensure_admission(&connection, actor, admission_id)?;
    let Some(visit_id) = visit_of(&connection, admission_id)? else {
        return Ok(Vec::new());
    };
    let mut orders = iv_repo::find_by_visit(&connection, visit_id)?;
    orders.retain(|order| order.status != "cancelled");
    Ok(orders)
}

pub fn admission_orders(
    db_path: &Path,
    actor: &SessionUser,
    admission_id: i64,
) -> Result<AdmissionOrders, AppError> {
    let iv_orders = list_active_iv_orders(db_path, actor, admission_id)?;
    let connection = db::open(db_path)?;
    let Some(visit_id) = visit_of(&connection, admission_id)? else {
        return Ok(AdmissionOrders { iv_orders, prescriptions: Vec::new(), pending_lab_orders: Vec::new() });
    };
    Ok(AdmissionOrders {
        iv_orders,
        prescriptions: nursing_orders_repo::prescriptions(&connection, visit_id)?,
        pending_lab_orders: nursing_orders_repo::pending_labs(&connection, visit_id)?,
    })
}

/// Nurses only move forward: ordered → running, running → completed.
pub fn update_iv_status(
    db_path: &Path,
    actor: &SessionUser,
    iv_order_id: i64,
    status: &str,
) -> Result<IvRecording, AppError> {
    let from = match status {
        "running" => "ordered",
        "completed" => "running",
        _ => {
            return Err(AppError::Validation(
                "status must be 'running' or 'completed'".into(),
            ))
        }
    };
    let mut connection = db::open(db_path)?;
    let order = iv_repo::find_by_id(&connection, iv_order_id)?
        .ok_or_else(|| AppError::NotFound(format!("IV order {iv_order_id}")))?;
    let admission_id = order.admission_id.ok_or_else(|| AppError::Domain {
        code: "IV_NOT_ON_ADMISSION",
        message: "This IV order is not on a current admission".into(),
    })?;
    let row = scope::ensure_admission(&connection, actor, admission_id)?;
    scope::ensure_active(&row)?;
    let transaction = connection.transaction()?;
    if !iv_repo::set_status(&transaction, iv_order_id, from, status, &actor.username)? {
        return Err(AppError::Domain {
            code: "IV_STATUS_INVALID",
            message: format!("This IV is {}; it cannot be marked {status}", order.status),
        });
    }
    audit_service::record_in(
        &transaction,
        "iv.status",
        "iv_recording",
        Some(&iv_order_id.to_string()),
        &format!("IV {} marked {status} on admission {admission_id}", order.medicine_name),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    iv_repo::find_by_id(&connection, iv_order_id)?
        .ok_or_else(|| AppError::InvariantViolated("IV order disappeared".into()))
}
