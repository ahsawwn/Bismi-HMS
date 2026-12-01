//! Editing a patient. The CNIC is the identity: the desk may fill in a missing
//! one, but only an admin may change or remove one, with a reason. Renames and
//! CNIC changes always leave an audit row.

use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

use super::identifiers::{cnic_key, mobile, phone_keys};
use super::{identity, validate};
use crate::db::{self, repositories::patient_repo};
use crate::errors::AppError;
use crate::models::patient::{DeskPatientUpdate, Patient, UpdatePatient};
use crate::models::user::{Role, SessionUser};
use crate::services::audit_service;

pub fn update(
    db_path: &Path,
    actor: &SessionUser,
    id: i64,
    input: DeskPatientUpdate,
) -> Result<Patient, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let current = patient_repo::find_by_id(&transaction, id)?
        .ok_or_else(|| AppError::NotFound(format!("patient {id}")))?;
    let mut next = input.patient;
    validate::updated_patient(&mut next)?;

    let cnic_event = cnic_change(actor, &current, &next, input.cnic_change_reason.as_deref())?;
    // Only a changed phone or CNIC is checked, so a legacy landline or an
    // already shared phone never blocks an unrelated correction.
    let new_phone = phone_keys(next.phone.as_deref()) != phone_keys(current.phone.as_deref());
    if new_phone {
        mobile(next.phone.as_deref())?;
    }
    let found = identity::matches(
        &transaction,
        cnic_event.as_ref().and(next.cnic.as_deref()),
        next.phone.as_deref().filter(|_| new_phone),
        Some(id),
    )?;
    identity::ensure_one_owner(&found)?;
    identity::ensure_new_cnic(&found)?;
    identity::ensure_phone_confirmed(&found, input.allow_shared_phone)?;
    next.notes = identity::shared_phone_notes(next.notes.as_deref(), &found);

    let saved = patient_repo::update(&transaction, id, &next)?;
    if saved.name != current.name {
        let summary = format!("Renamed \"{}\" to \"{}\"", current.name, saved.name);
        audit(&transaction, actor, id, "patient.rename", &summary)?;
    }
    if let Some((event, summary)) = cnic_event {
        audit(&transaction, actor, id, event, &summary)?;
    }
    let fields = changed_fields(&current, &saved);
    if !fields.is_empty() {
        let summary = format!("Changed {} of {}", fields.join(", "), saved.name);
        audit(&transaction, actor, id, "patient.update", &summary)?;
    }
    transaction.commit()?;
    Ok(saved)
}

type CnicEvent = (&'static str, String);

fn cnic_change(
    actor: &SessionUser,
    current: &Patient,
    next: &UpdatePatient,
    reason: Option<&str>,
) -> Result<Option<CnicEvent>, AppError> {
    let before = current.cnic.as_deref();
    let after = next.cnic.as_deref();
    if cnic_key(before) == cnic_key(after) {
        return Ok(None);
    }
    let Some(old) = before.filter(|_| cnic_key(before).is_some()) else {
        let summary = format!("Added CNIC {}", after.unwrap_or_default());
        return Ok(Some(("patient.cnic_add", summary)));
    };
    if actor.role != Role::Admin {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Only an admin can change a patient's CNIC".into(),
        });
    }
    let reason = reason.map(str::trim).unwrap_or_default();
    if reason.len() < 3 || reason.len() > 300 {
        return Err(AppError::Validation(
            "give a reason for changing the CNIC (3-300 characters)".into(),
        ));
    }
    if cnic_key(after).is_none() && validate::blank(next.cnic_reason.as_deref()) {
        return Err(AppError::Validation(
            "give the walk-in reason when removing a CNIC".into(),
        ));
    }
    let summary = format!("CNIC {old} → {}: {reason}", after.unwrap_or("none"));
    Ok(Some(("patient.cnic_change", summary)))
}

fn changed_fields(before: &Patient, after: &Patient) -> Vec<&'static str> {
    let pairs = [
        ("phone", before.phone != after.phone),
        ("alternate phone", before.alt_phone != after.alt_phone),
        ("gender", before.gender != after.gender),
        ("date of birth", before.date_of_birth != after.date_of_birth),
        ("age", before.age_years != after.age_years),
        ("address", before.address != after.address),
        ("blood group", before.blood_group != after.blood_group),
        ("allergies", before.allergies != after.allergies),
        ("chronic conditions", before.chronic_conditions != after.chronic_conditions),
        ("notes", before.notes != after.notes),
    ];
    pairs.into_iter().filter(|(_, changed)| *changed).map(|(name, _)| name).collect()
}

fn audit(
    connection: &Connection,
    actor: &SessionUser,
    id: i64,
    event: &str,
    summary: &str,
) -> Result<(), AppError> {
    let id = id.to_string();
    audit_service::record_in(connection, event, "patient", Some(&id), summary, Some(&actor.username))
}
