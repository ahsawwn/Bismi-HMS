//! Ward nursing (phone-only nurse role): ward board, vitals, append-only notes
//! and IV running/completed status. Every nurse read and write is ward-scoped
//! (`scope.rs`); doctors and front desk read vitals and notes unscoped.

use std::path::Path;

use crate::db::{self, repositories::nursing_repo};
use crate::errors::AppError;
use crate::models::nursing::{
    AdmissionDetail, AdmissionNote, NurseWard, Vitals, VitalsInput, WardAdmission, WardBed,
};
use crate::models::user::SessionUser;
use crate::services::audit_service;

mod orders;
mod scope;
mod vitals;

pub use orders::{
    add_iv_note, admission_orders, iv_vitals, list_active_iv_orders, list_iv_notes,
    list_ward_iv_orders, pause_iv, resume_iv, update_iv_status,
};
pub use vitals::clean as clean_vitals;
pub use scope::{ensure_admission, stay_ids, ward_scope, WardScope};

const DEFAULT_VITALS_LIMIT: i64 = 20;
const MAX_VITALS_LIMIT: i64 = 200;
const MAX_NOTE_LEN: usize = 2000;

/// Nurses get their one ward; admins every active ward.
pub fn list_wards(db_path: &Path, actor: &SessionUser) -> Result<Vec<NurseWard>, AppError> {
    let connection = db::open(db_path)?;
    let only = match ward_scope(&connection, actor)? {
        WardScope::All => None,
        WardScope::Ward(id) => Some(id),
    };
    nursing_repo::wards(&connection, only)
}

pub fn list_ward_beds(db_path: &Path, actor: &SessionUser, ward_id: i64) -> Result<Vec<WardBed>, AppError> {
    let connection = db::open(db_path)?;
    scope::ensure_ward(&connection, actor, ward_id)?;
    let mut beds = nursing_repo::ward_beds(&connection, ward_id)?;
    for bed in &mut beds {
        if let Some(admission_id) = bed.admission_id {
            let stay = scope::stay_ids(&connection, admission_id)?;
            bed.last_vitals_at = nursing_repo::last_vitals_at(&connection, &stay)?;
        }
    }
    Ok(beds)
}

pub fn list_ward_admissions(
    db_path: &Path,
    actor: &SessionUser,
    ward_id: i64,
) -> Result<Vec<WardAdmission>, AppError> {
    let connection = db::open(db_path)?;
    scope::ensure_ward(&connection, actor, ward_id)?;
    let mut admissions = nursing_repo::ward_admissions(&connection, ward_id)?;
    for admission in &mut admissions {
        let stay = scope::stay_ids(&connection, admission.admission_id)?;
        admission.last_vitals_at = nursing_repo::last_vitals_at(&connection, &stay)?;
    }
    Ok(admissions)
}

pub fn get_admission_detail(
    db_path: &Path,
    actor: &SessionUser,
    admission_id: i64,
) -> Result<AdmissionDetail, AppError> {
    let connection = db::open(db_path)?;
    scope::ensure_admission(&connection, actor, admission_id)?;
    let mut detail = nursing_repo::detail(&connection, admission_id)?
        .ok_or_else(|| AppError::NotFound(format!("admission {admission_id}")))?;
    let stay = scope::stay_ids(&connection, admission_id)?;
    detail.last_vitals_at = nursing_repo::last_vitals_at(&connection, &stay)?;
    Ok(detail)
}

pub fn record_vitals(
    db_path: &Path,
    actor: &SessionUser,
    admission_id: i64,
    input: VitalsInput,
) -> Result<Vitals, AppError> {
    let input = vitals::clean(input)?;
    let mut connection = db::open(db_path)?;
    let row = scope::ensure_admission(&connection, actor, admission_id)?;
    scope::ensure_active(&row)?;
    let transaction = connection.transaction()?;
    let id = nursing_repo::insert_vitals(&transaction, admission_id, actor.id, &input)?;
    audit_service::record_in(
        &transaction,
        "nursing.vitals.record",
        "admission",
        Some(&admission_id.to_string()),
        &format!("Vitals recorded for admission {admission_id}"),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    nursing_repo::find_vitals(&connection, id)?
        .ok_or_else(|| AppError::InvariantViolated("vitals disappeared".into()))
}

/// Newest first, across the whole stay (bed transfers included).
pub fn list_vitals(
    db_path: &Path,
    actor: &SessionUser,
    admission_id: i64,
    limit: Option<i64>,
) -> Result<Vec<Vitals>, AppError> {
    let limit = limit.unwrap_or(DEFAULT_VITALS_LIMIT).clamp(1, MAX_VITALS_LIMIT);
    let connection = db::open(db_path)?;
    scope::ensure_admission(&connection, actor, admission_id)?;
    let stay = scope::stay_ids(&connection, admission_id)?;
    nursing_repo::list_vitals(&connection, &stay, limit)
}

/// Oldest first, across the whole stay.
pub fn list_admission_notes(
    db_path: &Path,
    actor: &SessionUser,
    admission_id: i64,
) -> Result<Vec<AdmissionNote>, AppError> {
    let connection = db::open(db_path)?;
    scope::ensure_admission(&connection, actor, admission_id)?;
    let stay = scope::stay_ids(&connection, admission_id)?;
    nursing_repo::list_notes(&connection, &stay)
}

/// Append-only: there is no edit or delete, and database triggers refuse both.
pub fn add_admission_note(
    db_path: &Path,
    actor: &SessionUser,
    admission_id: i64,
    note: &str,
) -> Result<AdmissionNote, AppError> {
    let note = note.trim();
    if note.is_empty() || note.chars().count() > MAX_NOTE_LEN {
        return Err(AppError::Validation(format!(
            "Note must be 1-{MAX_NOTE_LEN} characters"
        )));
    }
    let mut connection = db::open(db_path)?;
    let row = scope::ensure_admission(&connection, actor, admission_id)?;
    scope::ensure_active(&row)?;
    let transaction = connection.transaction()?;
    let id = nursing_repo::insert_note(&transaction, admission_id, actor.id, note)?;
    audit_service::record_in(
        &transaction,
        "nursing.note.add",
        "admission",
        Some(&admission_id.to_string()),
        &format!("Nursing note added to admission {admission_id}"),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    let stay = scope::stay_ids(&connection, admission_id)?;
    nursing_repo::list_notes(&connection, &stay)?
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| AppError::InvariantViolated("note disappeared".into()))
}

#[cfg(test)]
#[path = "nursing_service/tests.rs"]
mod tests;
