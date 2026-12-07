use std::path::Path;

use crate::db::{self, repositories::iv_repo};
use crate::errors::AppError;
use crate::models::ipd::CreateAdmission;
use crate::models::iv::{ConvertIvToIpd, CreateIvRecording, IvRecording};
use crate::models::user::SessionUser;
use crate::services::{audit_service, doctor_scope, ipd_service};

fn clean(required: &str, value: Option<String>, max: usize) -> Result<Option<String>, AppError> {
    let trimmed = value
        .map(|item| item.trim().to_owned())
        .filter(|item| !item.is_empty());
    if trimmed.as_ref().is_some_and(|item| item.len() > max) {
        return Err(AppError::Validation(format!(
            "{required} must be at most {max} characters"
        )));
    }
    Ok(trimmed)
}

pub fn create(
    db_path: &Path,
    actor: &SessionUser,
    input: CreateIvRecording,
) -> Result<IvRecording, AppError> {
    let mut input = input;
    input.medicine_name = input.medicine_name.trim().to_owned();
    if input.medicine_name.is_empty() || input.medicine_name.len() > 120 {
        return Err(AppError::Validation(
            "Medicine name must be 1-120 characters".into(),
        ));
    }
    input.dosage = clean("Dosage", input.dosage, 80)?;
    input.frequency = clean("Frequency", input.frequency, 80)?;
    input.reason = clean("Reason", input.reason, 300)?;
    if input.visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }

    let mut connection = db::open(db_path)?;
    doctor_scope::ensure_visit_access(&connection, actor, input.visit_id)?;
    let visit = crate::db::repositories::visit_repo::find_summary(&connection, input.visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {}", input.visit_id)))?;
    if visit.status == "cancelled" {
        return Err(AppError::Domain {
            code: "VISIT_CANCELLED",
            message: "Cannot record IV medication on a cancelled visit".into(),
        });
    }
    let doctor_id = doctor_scope::scope(actor)
        .or(visit.doctor_id)
        .ok_or_else(|| {
            AppError::Validation("Assign a doctor before recording IV medication".into())
        })?;
    if doctor_scope::scope(actor).is_none() {
        let doctor = crate::db::repositories::doctor_repo::find_by_id(&connection, doctor_id)?
            .ok_or_else(|| AppError::NotFound(format!("doctor {doctor_id}")))?;
        if !doctor.active {
            return Err(AppError::Domain {
                code: "DOCTOR_INACTIVE",
                message: "The visiting doctor is inactive".into(),
            });
        }
    }

    let transaction = connection.transaction()?;
    let id = iv_repo::create(&transaction, &input, doctor_id, &actor.username)?;
    audit_service::record_in(
        &transaction,
        "iv.recording.create",
        "visit",
        Some(&input.visit_id.to_string()),
        &format!(
            "IV medication {} recorded for visit {}",
            input.medicine_name, input.visit_id
        ),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    drop(connection);

    let connection = db::open(db_path)?;
    iv_repo::find_by_visit(&connection, input.visit_id)?
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| AppError::InvariantViolated("IV recording disappeared".into()))
}

pub fn pending(db_path: &Path) -> Result<Vec<IvRecording>, AppError> {
    iv_repo::list_pending(&db::open(db_path)?)
}

pub fn for_visit(db_path: &Path, visit_id: i64) -> Result<Vec<IvRecording>, AppError> {
    if visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    iv_repo::find_by_visit(&db::open(db_path)?, visit_id)
}

/// A patient's IV orders, newest first. Doctors see their own orders only.
pub fn for_patient(
    db_path: &Path,
    patient_id: i64,
    actor: &SessionUser,
) -> Result<Vec<IvRecording>, AppError> {
    let connection = db::open(db_path)?;
    doctor_scope::ensure_patient_read(&connection, actor, patient_id)?;
    let mut recordings = iv_repo::find_by_patient(&connection, patient_id)?;
    if let Some(doctor_id) = doctor_scope::read_scope(&connection, actor)? {
        recordings.retain(|recording| recording.doctor_id == doctor_id);
    }
    Ok(recordings)
}

/// Front-desk conversion: the existing `admit` service owns all bed and
/// duplicate-stay guards. This wrapper only proves the IV order exists and
/// links the admission back to the original OPD visit.
pub fn convert_to_ipd(
    db_path: &Path,
    actor: &SessionUser,
    input: ConvertIvToIpd,
) -> Result<crate::models::ipd::Admission, AppError> {
    if input.visit_id <= 0 || input.bed_id <= 0 {
        return Err(AppError::Validation(
            "visitId and bedId must be positive".into(),
        ));
    }
    let notes = clean("Notes", input.notes, 300)?;
    let connection = db::open(db_path)?;
    let recordings = iv_repo::find_by_visit(&connection, input.visit_id)?;
    if recordings.is_empty() {
        return Err(AppError::Domain {
            code: "IV_RECORDING_REQUIRED",
            message: "Record IV medication before converting to inpatient".into(),
        });
    }
    let visit = crate::db::repositories::visit_repo::find_summary(&connection, input.visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {}", input.visit_id)))?;
    let patient_id = visit
        .patient_id
        .ok_or_else(|| AppError::Validation("Visit has no linked patient".into()))?;
    let doctor_id = visit.doctor_id;
    drop(connection);

    let admission = ipd_service::admit(
        db_path,
        CreateAdmission {
            patient_id,
            bed_id: input.bed_id,
            doctor_id,
            visit_id: Some(input.visit_id),
            daily_rate_paise: None,
            notes,
        },
        &actor.username,
    )?;
    audit_service::record(
        db_path,
        "iv.converted_to_ipd",
        "visit",
        Some(&input.visit_id.to_string()),
        &format!(
            "OPD visit {} converted to IPD admission {}",
            input.visit_id, admission.id
        ),
        Some(&actor.username),
    )?;
    Ok(admission)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::models::patient::CreatePatient;
    use crate::models::shift::OpenShift;
    use crate::models::user::Role;
    use crate::services::{doctor_service, patient_service, shift_service, visit_service};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_path(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bch-iv-{tag}-{nanos}.db"))
    }

    #[test]
    fn recording_requires_a_visit_and_is_scoped_to_its_doctor() {
        let path = test_path("scope");
        db::run_migrations(&path).expect("migrations");
        let patient = patient_service::create_or_find(
            &path,
            CreatePatient {
                name: "IV Patient".into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: None,
                gender: None,
                date_of_birth: None,
                age_years: None,
                address: None,
                blood_group: None,
                allergies: None,
                chronic_conditions: None,
                notes: None,
            },
        )
        .expect("patient");
        let doctor = doctor_service::create(
            &path,
            crate::models::doctor::CreateDoctor {
                name: "Dr IV".into(),
                specialty: None,
                default_fee_paise: 0,
                specialty_detail: None,
            },
        )
        .expect("doctor");
        let shift = shift_service::open(
            &path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-28".into(),
                opened_by: None,
                opening_cash_paise: 100_000,
            },
        )
        .expect("shift");
        let visit = visit_service::create(
            &path,
            crate::models::visit::CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: Some(doctor.id),
                notes: None,
            },
        )
        .expect("visit");

        let actor = SessionUser::test_as(1, "doc", "Doc", Role::Doctor, Some(doctor.id));
        let created = create(
            &path,
            &actor,
            CreateIvRecording {
                visit_id: visit.id,
                medicine_name: "Normal saline".into(),
                dosage: Some("1 L".into()),
                frequency: Some("once".into()),
                reason: Some("Dehydration".into()),
            },
        )
        .expect("recording");
        assert_eq!(created.visit_id, visit.id);
        assert_eq!(created.doctor_id, doctor.id);

        let other = SessionUser::test_as(2, "other", "Other", Role::Doctor, Some(doctor.id + 1));
        assert!(matches!(
            create(
                &path,
                &other,
                CreateIvRecording {
                    visit_id: visit.id,
                    medicine_name: "IV drug".into(),
                    dosage: None,
                    frequency: None,
                    reason: None,
                },
            ),
            Err(AppError::Domain { code, .. }) if code == "FORBIDDEN"
        ));
        std::fs::remove_file(path).ok();
    }
}
