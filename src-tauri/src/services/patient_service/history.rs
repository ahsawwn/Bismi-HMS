//! Reading one patient's record: every visit, the money and today's open visit.

use std::path::Path;

use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{patient_history_repo, patient_repo, patient_search_repo, shift_repo},
};
use crate::errors::AppError;
use crate::models::patient::{OpenVisit, PatientHistory};
use crate::models::role::Capability;
use crate::models::user::SessionUser;
use crate::services::doctor_scope;

/// Opening a patient's page. It also marks the patient as recently viewed, so
/// the caller must be the page itself. Doctors get their own visits only,
/// unless `clinical.doctors_see_all_patients` is on (the default).
pub fn history_for(
    db_path: &Path,
    patient_id: i64,
    actor: &SessionUser,
) -> Result<PatientHistory, AppError> {
    let connection = db::open(db_path)?;
    patient_repo::find_by_id(&connection, patient_id)?
        .ok_or_else(|| AppError::NotFound(format!("patient {patient_id}")))?;
    doctor_scope::ensure_patient_read(&connection, actor, patient_id)?;
    patient_search_repo::record_view(&connection, actor.id, patient_id)?;

    let mut visits = patient_history_repo::visits(&connection, patient_id)?;
    if let Some(doctor_id) = doctor_scope::read_scope(&connection, actor)? {
        visits.retain(|visit| visit.doctor_id == Some(doctor_id));
    }
    let billing = actor.permissions.contains(&Capability::Finance)
        && Capability::allowed_for(actor.role, Capability::Finance);
    if !billing {
        for visit in &mut visits {
            visit.invoice_number = None;
            visit.invoice_generated_at = None;
            visit.total_paise = None;
            visit.paid_paise = None;
            visit.balance_paise = None;
        }
        return Ok(PatientHistory {
            visits,
            money: None,
            outstanding: None,
        });
    }
    Ok(PatientHistory {
        money: Some(patient_history_repo::totals(&visits)),
        outstanding: Some(patient_history_repo::outstanding(&connection, patient_id)?),
        visits,
    })
}

/// The visit still open on the running shift's business date, if any.
pub fn open_visit(db_path: &Path, patient_id: i64) -> Result<Option<OpenVisit>, AppError> {
    let connection = db::open(db_path)?;
    match shift_repo::any_open(&connection)? {
        Some(shift) => open_visit_on(&connection, patient_id, &shift.business_date),
        None => Ok(None),
    }
}

pub fn open_visit_on(
    connection: &Connection,
    patient_id: i64,
    business_date: &str,
) -> Result<Option<OpenVisit>, AppError> {
    patient_history_repo::open_visit_on(connection, patient_id, business_date)
}
