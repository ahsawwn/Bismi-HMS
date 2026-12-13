//! Doctor's orders on the ward: read-only medicines and labs, plus the one
//! thing a nurse may change — an IV order's ordered → running → completed.

use std::path::Path;

use crate::db::{
    self,
    repositories::{iv_repo, nursing_orders_repo, nursing_repo},
};
use crate::errors::AppError;
use crate::models::iv::{IvNote, IvRecording, WardIvOrder};
use crate::models::nursing::{AdmissionOrders, Vitals};
use crate::models::user::SessionUser;
use crate::services::audit_service;

use super::scope;

const MAX_PAUSE_REASON_LEN: usize = 200;
const MAX_IV_NOTE_LEN: usize = 1000;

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

fn iv_admission(connection: &rusqlite::Connection, iv_order_id: i64) -> Result<(IvRecording, i64), AppError> {
    let order = iv_repo::find_by_id(connection, iv_order_id)?
        .ok_or_else(|| AppError::NotFound(format!("IV order {iv_order_id}")))?;
    let admission_id = order.admission_id.ok_or_else(|| AppError::Domain {
        code: "IV_NOT_ON_ADMISSION",
        message: "This IV order is not on a current admission".into(),
    })?;
    Ok((order, admission_id))
}

/// Pauses a running IV (flow stopped, resumable), with an optional reason —
/// "Pause/Stop" on the nurse's card. Never changes `status`, so a paused IV
/// still reads as `running` everywhere else.
pub fn pause_iv(
    db_path: &Path,
    actor: &SessionUser,
    iv_order_id: i64,
    reason: Option<String>,
) -> Result<IvRecording, AppError> {
    let reason = reason
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    if reason.as_ref().is_some_and(|value| value.len() > MAX_PAUSE_REASON_LEN) {
        return Err(AppError::Validation(format!(
            "Pause reason must be at most {MAX_PAUSE_REASON_LEN} characters"
        )));
    }
    let mut connection = db::open(db_path)?;
    let (order, admission_id) = iv_admission(&connection, iv_order_id)?;
    let row = scope::ensure_admission(&connection, actor, admission_id)?;
    scope::ensure_active(&row)?;
    let transaction = connection.transaction()?;
    if !iv_repo::pause(&transaction, iv_order_id, reason.as_deref(), &actor.username)? {
        return Err(AppError::Domain {
            code: "IV_STATUS_INVALID",
            message: format!("This IV is {}; it cannot be paused", order.status),
        });
    }
    audit_service::record_in(
        &transaction,
        "iv.pause",
        "iv_recording",
        Some(&iv_order_id.to_string()),
        &format!("IV {} paused on admission {admission_id}", order.medicine_name),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    iv_repo::find_by_id(&connection, iv_order_id)?
        .ok_or_else(|| AppError::InvariantViolated("IV order disappeared".into()))
}

pub fn resume_iv(db_path: &Path, actor: &SessionUser, iv_order_id: i64) -> Result<IvRecording, AppError> {
    let mut connection = db::open(db_path)?;
    let (order, admission_id) = iv_admission(&connection, iv_order_id)?;
    let row = scope::ensure_admission(&connection, actor, admission_id)?;
    scope::ensure_active(&row)?;
    let transaction = connection.transaction()?;
    if !iv_repo::resume(&transaction, iv_order_id, &actor.username)? {
        return Err(AppError::Domain {
            code: "IV_STATUS_INVALID",
            message: "This IV is not paused".into(),
        });
    }
    audit_service::record_in(
        &transaction,
        "iv.resume",
        "iv_recording",
        Some(&iv_order_id.to_string()),
        &format!("IV {} resumed on admission {admission_id}", order.medicine_name),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    iv_repo::find_by_id(&connection, iv_order_id)?
        .ok_or_else(|| AppError::InvariantViolated("IV order disappeared".into()))
}

/// Free-text note on a running IV (append-only, same shape as admission
/// notes). Nurse or doctor, same rule as `NURSING_NOTE_ROLES`.
pub fn add_iv_note(
    db_path: &Path,
    actor: &SessionUser,
    iv_order_id: i64,
    note: &str,
) -> Result<IvNote, AppError> {
    let note = note.trim();
    if note.is_empty() || note.chars().count() > MAX_IV_NOTE_LEN {
        return Err(AppError::Validation(format!(
            "Note must be 1-{MAX_IV_NOTE_LEN} characters"
        )));
    }
    let mut connection = db::open(db_path)?;
    let (_, admission_id) = iv_admission(&connection, iv_order_id)?;
    let row = scope::ensure_admission(&connection, actor, admission_id)?;
    scope::ensure_active(&row)?;
    let transaction = connection.transaction()?;
    let id = iv_repo::add_note(&transaction, iv_order_id, note, actor.id)?;
    audit_service::record_in(
        &transaction,
        "iv.note.add",
        "iv_recording",
        Some(&iv_order_id.to_string()),
        &format!("Note added to IV order {iv_order_id}"),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    iv_repo::find_notes(&connection, iv_order_id)?
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| AppError::InvariantViolated("IV note disappeared".into()))
}

pub fn list_iv_notes(
    db_path: &Path,
    actor: &SessionUser,
    iv_order_id: i64,
) -> Result<Vec<IvNote>, AppError> {
    let connection = db::open(db_path)?;
    let (_, admission_id) = iv_admission(&connection, iv_order_id)?;
    scope::ensure_admission(&connection, actor, admission_id)?;
    iv_repo::find_notes(&connection, iv_order_id)
}

/// The vital-sign readings recorded on this admission while this IV was
/// running (from its start to its completion, or to now if still running).
pub fn iv_vitals(
    db_path: &Path,
    actor: &SessionUser,
    iv_order_id: i64,
) -> Result<Vec<Vitals>, AppError> {
    let connection = db::open(db_path)?;
    let (order, admission_id) = iv_admission(&connection, iv_order_id)?;
    scope::ensure_admission(&connection, actor, admission_id)?;
    let Some(started_at) = order.started_at.clone() else {
        return Ok(Vec::new());
    };
    let stay = scope::stay_ids(&connection, admission_id)?;
    let all = nursing_repo::list_vitals(&connection, &stay, 200)?;
    Ok(all
        .into_iter()
        .filter(|vital| {
            vital.recorded_at >= started_at
                && match &order.completed_at {
                    Some(end) => &vital.recorded_at <= end,
                    None => true,
                }
        })
        .collect())
}

/// Active (ordered/running) IV orders across every current admission in a
/// ward, for the nurse's ward-wide "IV Orders" tab.
pub fn list_ward_iv_orders(
    db_path: &Path,
    actor: &SessionUser,
    ward_id: i64,
) -> Result<Vec<WardIvOrder>, AppError> {
    let connection = db::open(db_path)?;
    scope::ensure_ward(&connection, actor, ward_id)?;
    iv_repo::find_active_by_ward(&connection, ward_id)
}
