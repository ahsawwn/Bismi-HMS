//! Who owns a CNIC or a phone. Records are never merged here: every clash is
//! reported with the ids involved and a person decides.

use std::path::Path;

use rusqlite::Connection;

use super::identifiers::{cnic_key, phone_keys};
use crate::db::{
    self,
    repositories::{patient_repo, patient_search_repo},
};
use crate::errors::AppError;
use crate::models::patient::{IdentityMatches, Patient};

/// Live check while the desk types. `exclude_id` is the patient being edited.
pub fn check_identity(
    db_path: &Path,
    cnic: Option<&str>,
    phone: Option<&str>,
    exclude_id: Option<i64>,
) -> Result<IdentityMatches, AppError> {
    matches(&db::open(db_path)?, cnic, phone, exclude_id)
}

/// A missing CNIC matches nobody, so old records without one never clash.
pub(super) fn matches(
    connection: &Connection,
    cnic: Option<&str>,
    phone: Option<&str>,
    exclude_id: Option<i64>,
) -> Result<IdentityMatches, AppError> {
    let keep = |patient: &Patient| Some(patient.id) != exclude_id;
    let cnic_match = match cnic_key(cnic) {
        Some(key) => patient_repo::find_by_cnic(connection, &key)?.filter(keep),
        None => None,
    };
    let mut phone_matches = patient_search_repo::by_phone(connection, &phone_keys(phone))?;
    phone_matches.retain(keep);
    Ok(IdentityMatches {
        cnic_match,
        phone_matches,
    })
}

/// Hard block: the CNIC belongs to one patient and the phone to another.
pub(super) fn ensure_one_owner(found: &IdentityMatches) -> Result<(), AppError> {
    let Some(owner) = &found.cnic_match else {
        return Ok(());
    };
    if found.phone_matches.is_empty() || found.phone_matches.iter().any(|p| p.id == owner.id) {
        return Ok(());
    }
    let phone = &found.phone_matches[0];
    Err(AppError::PatientMatch {
        code: "PATIENT_CONFLICT",
        message: format!(
            "This phone belongs to {}, this CNIC belongs to {}. Which is correct? \
             Ask an admin to correct the wrong record.",
            named(phone),
            named(owner)
        ),
        ids: vec![phone.id, owner.id],
    })
}

/// The CNIC is already on a record: use that record instead.
pub(super) fn ensure_new_cnic(found: &IdentityMatches) -> Result<(), AppError> {
    match &found.cnic_match {
        None => Ok(()),
        Some(owner) => Err(AppError::PatientMatch {
            code: "PATIENT_EXISTS",
            message: format!("This patient already exists: {}", named(owner)),
            ids: vec![owner.id],
        }),
    }
}

/// Families share phones, so this only needs the desk's answer.
pub(super) fn ensure_phone_confirmed(
    found: &IdentityMatches,
    allow_shared: bool,
) -> Result<(), AppError> {
    if allow_shared || found.phone_matches.is_empty() {
        return Ok(());
    }
    Err(AppError::PatientMatch {
        code: "PHONE_IN_USE",
        message: format!(
            "This phone is used by {}. Same person?",
            named(&found.phone_matches[0])
        ),
        ids: found.phone_matches.iter().map(|p| p.id).collect(),
    })
}

/// Adds the "Shared phone with patient #X" flag for the first owner.
pub(super) fn shared_phone_notes(notes: Option<&str>, found: &IdentityMatches) -> Option<String> {
    let notes = notes.map(str::trim).filter(|text| !text.is_empty());
    let Some(owner) = found.phone_matches.first() else {
        return notes.map(str::to_owned);
    };
    let flag = format!("Shared phone with patient #{}", owner.id);
    match notes {
        Some(text) if text.contains(&flag) => Some(text.to_owned()),
        Some(text) => Some(format!("{text}\n{flag}")),
        None => Some(flag),
    }
}

fn named(patient: &Patient) -> String {
    format!("{} (#{})", patient.name, patient.id)
}
