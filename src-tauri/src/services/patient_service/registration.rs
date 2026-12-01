//! Registering a patient at the desk or the lab counter.

use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

use super::{identifiers, identity, validate};
use crate::db::{
    self,
    repositories::{patient_repo, patient_search_repo},
};
use crate::errors::AppError;
use crate::models::patient::{CreatePatient, DeskPatient, IdentityMatches, Patient};
use crate::models::user::SessionUser;
use crate::services::audit_service;

const CNIC_REQUIRED: &str =
    "CNIC is required; select \"No CNIC (walk-in)\" and give a reason";

/// Desk-facing creation, on its own (the reception flow uses `register_in`).
pub fn create_from_desk(
    db_path: &Path,
    actor: &SessionUser,
    input: DeskPatient,
) -> Result<Patient, AppError> {
    let mut connection = db::open(db_path)?;
    // Immediate: two desks typing the same CNIC must not both pass the check.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let patient = register_in(&transaction, actor, input)?;
    transaction.commit()?;
    Ok(patient)
}

/// A CNIC or a walk-in reason, a gender, and an age or date of birth are
/// mandatory. An existing CNIC is never registered twice.
pub fn register_in(
    connection: &Connection,
    actor: &SessionUser,
    input: DeskPatient,
) -> Result<Patient, AppError> {
    let mut patient = input.patient;
    if validate::blank(patient.cnic.as_deref()) && validate::blank(patient.cnic_reason.as_deref())
    {
        return Err(AppError::Validation(CNIC_REQUIRED.into()));
    }
    validate::new_patient(&mut patient)?;
    if patient.gender.is_none() {
        return Err(AppError::Validation("gender is required".into()));
    }
    if patient.age_years.is_none() {
        return Err(AppError::Validation("age or date of birth is required".into()));
    }
    identifiers::mobile(patient.phone.as_deref())?;

    let found = find(connection, &patient)?;
    identity::ensure_one_owner(&found)?;
    identity::ensure_new_cnic(&found)?;
    create(connection, actor, patient, &found, input.allow_shared_phone)
}

/// The lab counter: a known CNIC is the same person, but a phone match asks
/// first. `existing_id` is the answer "Yes, same person".
pub fn register_for_lab(
    connection: &Connection,
    actor: &SessionUser,
    mut patient: CreatePatient,
    existing_id: Option<i64>,
    allow_shared_phone: bool,
) -> Result<Patient, AppError> {
    if let Some(id) = existing_id {
        return patient_repo::find_by_id(connection, id)?
            .ok_or_else(|| AppError::NotFound(format!("patient {id}")));
    }
    validate::new_patient(&mut patient)?;
    let found = find(connection, &patient)?;
    identity::ensure_one_owner(&found)?;
    if let Some(known) = found.cnic_match {
        return Ok(known);
    }
    create(connection, actor, patient, &found, allow_shared_phone)
}

fn find(connection: &Connection, patient: &CreatePatient) -> Result<IdentityMatches, AppError> {
    let (cnic, phone) = (patient.cnic.as_deref(), patient.phone.as_deref());
    identity::matches(connection, cnic, phone, None)
}

fn create(
    connection: &Connection,
    actor: &SessionUser,
    mut patient: CreatePatient,
    found: &IdentityMatches,
    allow_shared_phone: bool,
) -> Result<Patient, AppError> {
    identity::ensure_phone_confirmed(found, allow_shared_phone)?;
    patient.notes = identity::shared_phone_notes(patient.notes.as_deref(), found);
    let created = patient_repo::create(connection, &patient)?;
    patient_search_repo::record_view(connection, actor.id, created.id)?;
    let how = match created.cnic_reason.as_deref() {
        Some(reason) if created.cnic.is_none() => format!(" without CNIC: {reason}"),
        _ => String::new(),
    };
    audit_service::record_in(
        connection,
        "patient.create",
        "patient",
        Some(&created.id.to_string()),
        &format!("Registered {}{how}", created.name),
        Some(&actor.username),
    )?;
    Ok(created)
}
