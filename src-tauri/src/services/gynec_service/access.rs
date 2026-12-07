//! Who may see and record obstetric data. The specialty gate lives here, never
//! only in the UI: a doctor writes only when their specialty is gynecology or
//! obstetrics. Admin passes. Nurses read their own ward's admitted patients.

use rusqlite::{params, Connection};

use crate::db::repositories::doctor_repo;
use crate::errors::AppError;
use crate::models::user::{Role, SessionUser};
use crate::services::{doctor_scope, nursing_service};

/// "Gynecology", "Obstetrics", "OB/GYN", "Gynaecologist", … in the specialty
/// or its sub-category.
pub fn is_gynec_specialty(specialty: Option<&str>, detail: Option<&str>) -> bool {
    [specialty, detail].into_iter().flatten().any(|value| {
        let lower = value.to_lowercase();
        lower.contains("gyn") || lower.contains("obst") || lower.contains("ob/") || lower.contains("obgyn")
    })
}

pub fn doctor_is_gynec(conn: &Connection, doctor_id: Option<i64>) -> Result<bool, AppError> {
    let Some(id) = doctor_id else { return Ok(false) };
    Ok(doctor_repo::find_by_id(conn, id)?
        .is_some_and(|doctor| is_gynec_specialty(doctor.specialty.as_deref(), doctor.specialty_detail.as_deref())))
}

/// The consult section shows for a gynec doctor; for admin it follows the
/// visit's doctor.
pub fn workflow_enabled(conn: &Connection, actor: &SessionUser, visit_doctor: Option<i64>) -> Result<bool, AppError> {
    match actor.role {
        Role::Doctor => doctor_is_gynec(conn, actor.doctor_id),
        Role::Admin => doctor_is_gynec(conn, visit_doctor),
        _ => Ok(false),
    }
}

pub fn ensure_writer(conn: &Connection, actor: &SessionUser) -> Result<(), AppError> {
    let allowed = match actor.role {
        Role::Admin => true,
        Role::Doctor => doctor_is_gynec(conn, actor.doctor_id)?,
        _ => false,
    };
    if allowed {
        Ok(())
    } else {
        Err(AppError::Domain {
            code: "GYNEC_SPECIALTY_REQUIRED",
            message: "Only a gynecology / obstetrics doctor can record this".into(),
        })
    }
}

fn forbidden() -> AppError {
    AppError::Domain { code: "FORBIDDEN", message: "This patient is not admitted on your ward".into() }
}

pub fn ensure_patient_read(conn: &Connection, actor: &SessionUser, patient_id: i64) -> Result<(), AppError> {
    if actor.role != Role::Nurse {
        return doctor_scope::ensure_patient_read(conn, actor, patient_id);
    }
    match nursing_service::ward_scope(conn, actor)? {
        nursing_service::WardScope::All => Ok(()),
        nursing_service::WardScope::Ward(ward) => {
            let admitted: bool = conn.query_row(
                "SELECT EXISTS (SELECT 1 FROM admissions a JOIN beds b ON b.id = a.bed_id
                  WHERE a.patient_id = ?1 AND a.status = 'admitted' AND b.ward_id = ?2)",
                params![patient_id, ward],
                |row| row.get(0),
            )?;
            if admitted { Ok(()) } else { Err(forbidden()) }
        }
    }
}

/// Patient-level writes: a doctor needs the patient on one of their visits.
pub fn ensure_patient_write(conn: &Connection, actor: &SessionUser, patient_id: i64) -> Result<(), AppError> {
    ensure_writer(conn, actor)?;
    doctor_scope::ensure_patient_access(conn, actor, patient_id)
}
