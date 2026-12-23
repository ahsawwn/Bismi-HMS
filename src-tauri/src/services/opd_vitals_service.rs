//! OPD vitals: a nurse (or admin) records vitals for one of today's out-patient
//! visits. Rows live in `patient_vitals` with `visit_id` set and no admission;
//! admission vitals stay in `nursing_service`. Vitals are optional: nothing
//! here blocks a consult or a prescription.

use std::path::Path;

use crate::db::{self, repositories::opd_vitals_repo};
use crate::errors::AppError;
use crate::models::nursing::VitalsInput;
use crate::models::opd_vitals::{OpdVitalsQueueRow, VisitVitals};
use crate::models::user::SessionUser;
use crate::services::{attendance_service, audit_service, doctor_scope, nursing_service};

pub mod print;
#[cfg(test)]
mod tests;

pub fn record(
    db_path: &Path,
    actor: &SessionUser,
    visit_id: i64,
    input: VitalsInput,
) -> Result<VisitVitals, AppError> {
    let input = nursing_service::clean_vitals(input)?;
    let mut connection = db::open(db_path)?;
    let gate = opd_vitals_repo::visit_gate(&connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    if gate.status == "cancelled" {
        return Err(AppError::Domain { code: "VISIT_CANCELLED", message: "This visit was cancelled".into() });
    }
    if gate.visit_type == "ipd" {
        return Err(AppError::Domain {
            code: "VISIT_IS_ADMISSION",
            message: "Record vitals for admitted patients from the ward".into(),
        });
    }
    let today = attendance_service::today();
    let on_date = if gate.visit_type == "home_visit" {
        gate.home_visit_scheduled_at.as_deref().and_then(|s| s.get(..10))
    } else {
        gate.business_date.as_deref()
    };
    if on_date != Some(today.as_str()) {
        return Err(AppError::Domain {
            code: "VISIT_NOT_TODAY",
            message: "Vitals can only be recorded for today's visits".into(),
        });
    }
    let transaction = connection.transaction()?;
    let id = opd_vitals_repo::insert(&transaction, visit_id, actor.id, &input)?;
    audit_service::record_in(
        &transaction,
        "nursing.vitals.record_opd",
        "visit",
        Some(&visit_id.to_string()),
        &format!("OPD vitals recorded for visit {visit_id}"),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    opd_vitals_repo::find(&connection, id)?
        .ok_or_else(|| AppError::InvariantViolated("vitals disappeared".into()))
}

/// This visit's readings only, newest first. Doctors are held to their read scope.
pub fn list_for_visit(db_path: &Path, actor: &SessionUser, visit_id: i64) -> Result<Vec<VisitVitals>, AppError> {
    let connection = db::open(db_path)?;
    doctor_scope::ensure_visit_read(&connection, actor, visit_id)?;
    opd_vitals_repo::list_for_visit(&connection, visit_id)
}

/// Today's out-patient and walk-in lab visits with their vitals status.
pub fn today_queue(db_path: &Path) -> Result<Vec<OpdVitalsQueueRow>, AppError> {
    let connection = db::open(db_path)?;
    opd_vitals_repo::queue(&connection, &attendance_service::today())
}

/// Every reading on this patient's visits, newest first — the doctor's
/// historical view. Doctors are held to their read scope.
pub fn list_for_patient(db_path: &Path, actor: &SessionUser, patient_id: i64) -> Result<Vec<VisitVitals>, AppError> {
    let connection = db::open(db_path)?;
    doctor_scope::ensure_patient_read(&connection, actor, patient_id)?;
    opd_vitals_repo::list_for_patient(&connection, patient_id)
}
