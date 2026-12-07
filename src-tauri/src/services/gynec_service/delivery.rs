//! Ending a pregnancy: a delivery record (→ `delivered`) or a closing status.
//! Pregnancy rows are never deleted.

use std::path::Path;

use super::{access, find_row, not_active, to_pregnancy, validate};
use crate::db::{self, repositories::gynec_repo};
use crate::errors::AppError;
use crate::models::gynec::{ClosePregnancyInput, DeliveryInput, Pregnancy};
use crate::models::user::SessionUser;
use crate::services::audit_service;

const CLOSING: [&str; 3] = ["miscarried", "terminated", "transferred"];

pub fn record_delivery(db_path: &Path, actor: &SessionUser, pregnancy_id: i64, input: DeliveryInput) -> Result<Pregnancy, AppError> {
    let mut conn = db::open(db_path)?;
    let row = find_row(&conn, pregnancy_id)?;
    access::ensure_patient_write(&conn, actor, row.patient_id)?;
    if row.status != "active" {
        return Err(not_active());
    }
    let values = validate::delivery(input)?;
    if let Some(surgery_id) = values.surgery_id {
        match gynec_repo::surgery_patient(&conn, surgery_id)? {
            None => return Err(AppError::NotFound(format!("surgery {surgery_id}"))),
            Some(owner) if owner != Some(row.patient_id) => {
                return Err(AppError::Validation("That surgery belongs to another patient".into()))
            }
            Some(_) => {}
        }
    }
    let tx = conn.transaction()?;
    let id = gynec_repo::insert_delivery(&tx, pregnancy_id, &values, actor.id)?;
    gynec_repo::close_pregnancy(&tx, pregnancy_id, "delivered", None)?;
    audit_service::record_in(&tx, "gynec.delivery.record", "delivery", Some(&id.to_string()),
        &format!("Delivery ({}, {}) for pregnancy #{pregnancy_id}", values.delivery_type, values.outcome),
        Some(&actor.username))?;
    tx.commit()?;
    to_pregnancy(find_row(&conn, pregnancy_id)?)
}

pub fn close_pregnancy(db_path: &Path, actor: &SessionUser, pregnancy_id: i64, input: ClosePregnancyInput) -> Result<Pregnancy, AppError> {
    let conn = db::open(db_path)?;
    let row = find_row(&conn, pregnancy_id)?;
    access::ensure_patient_write(&conn, actor, row.patient_id)?;
    if row.status != "active" {
        return Err(not_active());
    }
    let status = input.status.trim();
    if !CLOSING.contains(&status) {
        return Err(AppError::Validation("Status must be miscarried, terminated or transferred".into()));
    }
    let note = validate::clean(input.note);
    gynec_repo::close_pregnancy(&conn, pregnancy_id, status, note.as_deref())?;
    audit_service::record_in(&conn, "gynec.pregnancy.close", "pregnancy", Some(&pregnancy_id.to_string()),
        &format!("Pregnancy #{pregnancy_id} marked {status}"), Some(&actor.username))?;
    to_pregnancy(find_row(&conn, pregnancy_id)?)
}
