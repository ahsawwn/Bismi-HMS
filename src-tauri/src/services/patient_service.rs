//! Patients: reading, searching and the internal find-or-create. Desk rules
//! (conflicts, walk-ins, audited edits) live in `registration` and `edit`.

mod edit;
mod history;
mod identifiers;
mod identity;
mod import;
mod registration;
mod validate;

use std::path::Path;

use crate::db::{
    self,
    repositories::{patient_repo, patient_search_repo},
};
use crate::errors::AppError;
#[cfg(test)]
use crate::models::patient::CreatePatient;
use crate::models::patient::{Patient, PatientSummary};
use crate::models::user::{Role, SessionUser};
use crate::services::doctor_scope;

pub use edit::update;
pub use history::{history_for, open_visit, open_visit_on};
pub use identity::check_identity;
pub use import::import;
pub use registration::{create_from_desk, register_for_lab, register_in};

/// Wording stored when an internal caller creates a patient with no CNIC.
pub const WALK_IN_REASON: &str = "No CNIC available (walk-in)";

pub fn list(db_path: &Path) -> Result<Vec<PatientSummary>, AppError> {
    patient_repo::list(&db::open(db_path)?)
}

/// Clinical roles can browse patients but never see billed totals.
pub fn list_clinical(db_path: &Path) -> Result<Vec<PatientSummary>, AppError> {
    Ok(list(db_path)?
        .into_iter()
        .map(|mut summary| {
            summary.total_billed_paise = 0;
            summary
        })
        .collect())
}

/// CNIC or phone (with or without dashes, +92 or 0), otherwise the name.
pub fn search(db_path: &Path, query: &str) -> Result<Vec<Patient>, AppError> {
    search_in(&db::open(db_path)?, query, 20)
}

pub fn search_in(
    connection: &rusqlite::Connection,
    query: &str,
    limit: i64,
) -> Result<Vec<Patient>, AppError> {
    let query = query.trim();
    match identifiers::digits_query(query) {
        Some(digits) => {
            let local = identifiers::local_phone(&digits);
            patient_search_repo::by_digits(connection, &digits, &local, limit)
        }
        None => patient_search_repo::by_name(connection, query, limit),
    }
}

pub fn get(db_path: &Path, id: i64) -> Result<Patient, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    patient_repo::find_by_id(&db::open(db_path)?, id)?
        .ok_or_else(|| AppError::NotFound(format!("patient {id}")))
}

/// Role-aware patient list: clinical roles lose billed totals, and doctors
/// only see patients they have treated.
pub fn list_for(db_path: &Path, actor: &SessionUser) -> Result<Vec<PatientSummary>, AppError> {
    let mut patients = if matches!(actor.role, Role::Doctor | Role::Lab | Role::Nurse) {
        list_clinical(db_path)?
    } else {
        list(db_path)?
    };
    if let Some(doctor_id) = doctor_scope::scope(actor) {
        let allowed = doctor_scope::doctor_patient_ids(&db::open(db_path)?, doctor_id)?;
        patients.retain(|summary| allowed.contains(&summary.patient.id));
    }
    Ok(patients)
}

pub fn search_for(
    db_path: &Path,
    query: &str,
    actor: &SessionUser,
) -> Result<Vec<Patient>, AppError> {
    own_patients(db_path, search(db_path, query)?, actor)
}

pub fn get_for(db_path: &Path, id: i64, actor: &SessionUser) -> Result<Patient, AppError> {
    let patient = get(db_path, id)?;
    doctor_scope::ensure_patient_read(&db::open(db_path)?, actor, id)?;
    Ok(patient)
}

/// Patients this user last opened or registered, newest first.
pub fn recent_for(
    db_path: &Path,
    actor: &SessionUser,
    today_only: bool,
) -> Result<Vec<Patient>, AppError> {
    let recent = patient_search_repo::recent(&db::open(db_path)?, actor.id, today_only)?;
    let mut patients = own_patients(db_path, recent, actor)?;
    patients.truncate(10);
    Ok(patients)
}

fn own_patients(
    db_path: &Path,
    mut patients: Vec<Patient>,
    actor: &SessionUser,
) -> Result<Vec<Patient>, AppError> {
    let connection = db::open(db_path)?;
    if let Some(doctor_id) = doctor_scope::read_scope(&connection, actor)? {
        let allowed = doctor_scope::doctor_patient_ids(&connection, doctor_id)?;
        patients.retain(|patient| allowed.contains(&patient.id));
    }
    Ok(patients)
}

/// Creates a patient unless a phone number or CNIC already identifies one.
/// Test fixtures only: real patients go through `registration`, which asks
/// before reusing a phone's owner.
#[cfg(test)]
pub fn create_or_find(db_path: &Path, mut input: CreatePatient) -> Result<Patient, AppError> {
    validate::new_patient(&mut input)?;
    let connection = db::open(db_path)?;
    let found = identity::matches(
        &connection,
        input.cnic.as_deref(),
        input.phone.as_deref(),
        None,
    )?;
    identity::ensure_one_owner(&found)?;
    if let Some(existing) = found
        .cnic_match
        .or_else(|| found.phone_matches.into_iter().next())
    {
        return Ok(existing);
    }
    patient_repo::create(&connection, &input)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod registration_tests;
