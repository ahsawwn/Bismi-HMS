//! The doctor's phone patient lookup: search or recent patients as cards, and
//! a read-only header with who to call about today's open visit. Reads go
//! through `doctor_scope::read_scope`, so `clinical.doctors_see_all_patients`
//! decides whether a doctor reaches every patient or only their own.

use std::path::Path;

use crate::db::{
    self,
    repositories::{patient_lookup_repo, patient_repo, shift_repo},
};
use crate::errors::AppError;
use crate::models::patient::{OtherDoctorVisit, Patient, PatientCard, PatientLookup};
use crate::models::user::SessionUser;
use crate::services::{doctor_scope, patient_service};

const RECENT_LIMIT: i64 = 10;

/// A blank query lists the last patients this doctor consulted.
pub fn lookup_patients(
    db_path: &Path,
    actor: &SessionUser,
    query: &str,
) -> Result<Vec<PatientCard>, AppError> {
    let patients = if query.trim().is_empty() {
        recent_consulted(db_path, actor)?
    } else {
        patient_service::search_for(db_path, query, actor)?
    };
    let connection = db::open(db_path)?;
    let only_doctor = doctor_scope::read_scope(&connection, actor)?;
    patients
        .into_iter()
        .map(|patient| {
            let last = patient_lookup_repo::last_visit(&connection, patient.id, only_doctor)?;
            Ok(match last {
                Some(last) => PatientCard {
                    last_visit_at: Some(last.created_at),
                    last_diagnosis: last.diagnosis.filter(|text| !text.trim().is_empty()),
                    last_doctor_name: last
                        .doctor_name
                        .filter(|_| last.doctor_id.is_some() && last.doctor_id != actor.doctor_id),
                    patient,
                },
                None => PatientCard {
                    patient,
                    last_visit_at: None,
                    last_diagnosis: None,
                    last_doctor_name: None,
                },
            })
        })
        .collect()
}

pub fn get_patient_lookup(
    db_path: &Path,
    actor: &SessionUser,
    patient_id: i64,
) -> Result<PatientLookup, AppError> {
    if patient_id <= 0 {
        return Err(AppError::Validation("patientId must be positive".into()));
    }
    let connection = db::open(db_path)?;
    let patient = patient_repo::find_by_id(&connection, patient_id)?
        .ok_or_else(|| AppError::NotFound(format!("patient {patient_id}")))?;
    doctor_scope::ensure_patient_read(&connection, actor, patient_id)?;
    let open = match shift_repo::any_open(&connection)? {
        Some(shift) => {
            patient_lookup_repo::open_visit_doctor(&connection, patient_id, &shift.business_date)?
        }
        None => None,
    };
    let other_doctor_visit = open.and_then(|visit| {
        let user_id = visit.doctor_user_id.filter(|id| *id != actor.id)?;
        if visit.doctor_id.is_none() || visit.doctor_id == actor.doctor_id {
            return None;
        }
        Some(OtherDoctorVisit {
            visit_id: visit.visit_id,
            token_label: visit.token_label,
            doctor_name: visit.doctor_name,
            doctor_user_id: user_id,
        })
    });
    Ok(PatientLookup {
        patient,
        other_doctor_visit,
    })
}

fn recent_consulted(db_path: &Path, actor: &SessionUser) -> Result<Vec<Patient>, AppError> {
    let Some(doctor_id) = actor.doctor_id else {
        return Ok(Vec::new());
    };
    let connection = db::open(db_path)?;
    patient_lookup_repo::consulted_patient_ids(&connection, doctor_id, RECENT_LIMIT)?
        .into_iter()
        .filter_map(|id| patient_repo::find_by_id(&connection, id).transpose())
        .collect()
}

#[cfg(test)]
#[path = "patient_lookup_service_tests.rs"]
mod tests;
