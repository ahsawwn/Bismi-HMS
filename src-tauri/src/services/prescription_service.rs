use std::path::Path;

use chrono::NaiveDate;

use crate::db::{
    self,
    repositories::{prescription_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::prescription::{
    CreatePrescription, PrescriptionDetail, PrescriptionItemInput, UpdatePrescription,
};
use crate::models::user::{Role, SessionUser};
use crate::services::{doctor_scope, visit_service};

pub fn list_for_visit(db_path: &Path, visit_id: i64) -> Result<Vec<PrescriptionDetail>, AppError> {
    if visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    prescription_repo::list_for_visit(&db::open(db_path)?, visit_id)
}

pub fn list_for_patient(
    db_path: &Path,
    patient_id: i64,
) -> Result<Vec<PrescriptionDetail>, AppError> {
    if patient_id <= 0 {
        return Err(AppError::Validation("patientId must be positive".into()));
    }
    prescription_repo::list_for_patient(&db::open(db_path)?, patient_id)
}

pub fn get(db_path: &Path, id: i64) -> Result<PrescriptionDetail, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    prescription_repo::find_by_id(&db::open(db_path)?, id)?
        .ok_or_else(|| AppError::NotFound(format!("prescription {id}")))
}

pub fn list_for_visit_for(
    db_path: &Path,
    visit_id: i64,
    actor: &SessionUser,
) -> Result<Vec<PrescriptionDetail>, AppError> {
    doctor_scope::ensure_visit_access(&db::open(db_path)?, actor, visit_id)?;
    list_for_visit(db_path, visit_id)
}

/// Doctors see only the prescriptions they wrote for a patient they treat.
pub fn list_for_patient_for(
    db_path: &Path,
    patient_id: i64,
    actor: &SessionUser,
) -> Result<Vec<PrescriptionDetail>, AppError> {
    let connection = db::open(db_path)?;
    let Some(doctor_id) = doctor_scope::read_scope(&connection, actor)? else {
        return list_for_patient(db_path, patient_id);
    };
    doctor_scope::ensure_patient_access(&connection, actor, patient_id)?;
    Ok(list_for_patient(db_path, patient_id)?
        .into_iter()
        .filter(|detail| detail.prescription.doctor_id == Some(doctor_id))
        .collect())
}

pub fn get_for(
    db_path: &Path,
    id: i64,
    actor: &SessionUser,
) -> Result<PrescriptionDetail, AppError> {
    let detail = get(db_path, id)?;
    doctor_scope::ensure_visit_access(&db::open(db_path)?, actor, detail.prescription.visit_id)?;
    Ok(detail)
}

fn ensure_author_for_doctor(actor: &SessionUser, doctor_id: Option<i64>) -> Result<(), AppError> {
    if actor.role == Role::Doctor && doctor_id != actor.doctor_id {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "This prescription belongs to another doctor".into(),
        });
    }
    Ok(())
}

pub fn create(
    db_path: &Path,
    input: CreatePrescription,
    actor: &SessionUser,
) -> Result<PrescriptionDetail, AppError> {
    validate(
        &input.doctor_id,
        &input.complaints,
        &input.diagnosis,
        &input.advice,
        input.follow_up_on.as_deref(),
        &input.items,
    )?;

    let mut connection = db::open(db_path)?;
    doctor_scope::ensure_visit_access(&connection, actor, input.visit_id)?;
    ensure_author_for_doctor(actor, input.doctor_id)?;
    visit_service::assert_mutable_on(&connection, input.visit_id)?;
    if let Some(doctor_id) = input.doctor_id {
        if !visit_repo::doctor_active(&connection, doctor_id)? {
            return Err(AppError::Validation("doctor is not active".into()));
        }
    }
    let transaction = connection.transaction()?;
    let detail = prescription_repo::create(&transaction, &input)?;
    transaction.commit()?;
    Ok(detail)
}

pub fn update(
    db_path: &Path,
    id: i64,
    input: UpdatePrescription,
    actor: &SessionUser,
) -> Result<PrescriptionDetail, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    validate(
        &input.doctor_id,
        &input.complaints,
        &input.diagnosis,
        &input.advice,
        input.follow_up_on.as_deref(),
        &input.items,
    )?;

    let mut connection = db::open(db_path)?;
    let visit_id = prescription_repo::visit_id_for(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("prescription {id}")))?;
    doctor_scope::ensure_visit_access(&connection, actor, visit_id)?;
    ensure_author_for_doctor(actor, input.doctor_id)?;
    visit_service::assert_mutable_on(&connection, visit_id)?;
    if let Some(doctor_id) = input.doctor_id {
        if !visit_repo::doctor_active(&connection, doctor_id)? {
            return Err(AppError::Validation("doctor is not active".into()));
        }
    }
    let transaction = connection.transaction()?;
    let detail = prescription_repo::update(&transaction, id, &input)?;
    transaction.commit()?;
    Ok(detail)
}

pub fn delete(db_path: &Path, id: i64, actor: &SessionUser) -> Result<bool, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let mut connection = db::open(db_path)?;
    let visit_id = prescription_repo::visit_id_for(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("prescription {id}")))?;
    doctor_scope::ensure_visit_access(&connection, actor, visit_id)?;
    visit_service::assert_mutable_on(&connection, visit_id)?;
    let transaction = connection.transaction()?;
    let deleted = prescription_repo::delete(&transaction, id)?;
    transaction.commit()?;
    Ok(deleted)
}

fn validate(
    doctor_id: &Option<i64>,
    complaints: &Option<String>,
    diagnosis: &Option<String>,
    advice: &Option<String>,
    follow_up_on: Option<&str>,
    items: &[PrescriptionItemInput],
) -> Result<(), AppError> {
    if let Some(id) = doctor_id {
        if *id <= 0 {
            return Err(AppError::Validation("doctorId must be positive".into()));
        }
    }
    validate_optional(complaints, 1000, "complaints")?;
    validate_optional(diagnosis, 1000, "diagnosis")?;
    validate_optional(advice, 1000, "advice")?;
    if follow_up_on.is_some_and(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").is_err()) {
        return Err(AppError::Validation("followUpOn must be YYYY-MM-DD".into()));
    }
    if items.len() > 100 {
        return Err(AppError::Validation(
            "a prescription may contain at most 100 medicines".into(),
        ));
    }
    for item in items {
        let name = item.medicine_name.trim();
        if name.is_empty() || name.len() > 200 {
            return Err(AppError::Validation(
                "medicine name must be 1-200 characters".into(),
            ));
        }
        validate_optional(&item.dosage, 100, "dosage")?;
        validate_optional(&item.frequency, 100, "frequency")?;
        validate_optional(&item.instructions, 300, "instructions")?;
        if item
            .duration_days
            .is_some_and(|days| !(0..=3650).contains(&days))
        {
            return Err(AppError::Validation("durationDays must be 0-3650".into()));
        }
    }
    Ok(())
}

fn validate_optional(value: &Option<String>, max: usize, label: &str) -> Result<(), AppError> {
    if value
        .as_deref()
        .is_some_and(|value| value.trim().len() > max)
    {
        Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::db::repositories::patient_repo;
    use crate::models::patient::CreatePatient;
    use crate::models::shift::OpenShift;
    use crate::models::visit::CreateVisit;
    use crate::services::{shift_service, visit_service};

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-presc-test-{nanos}.db"))
    }

    fn seed_visit(path: &Path) -> i64 {
        db::run_migrations(path).expect("migrations");
        let patient = patient_repo::create(
            &db::open(path).expect("connection"),
            &CreatePatient {
                name: "Patient".into(),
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
        let shift = shift_service::open(
            path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        visit_service::create(
            path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: None,
                notes: None,
            },
        )
        .expect("visit")
        .id
    }

    fn item(name: &str) -> PrescriptionItemInput {
        PrescriptionItemInput {
            medicine_name: name.into(),
            dosage: Some("1-0-1".into()),
            frequency: Some("after meals".into()),
            duration_days: Some(5),
            instructions: None,
            drug_id: None,
        }
    }

    #[test]
    fn create_update_delete_require_visit_owner() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let owner = doctor_scope::linked_doctor_for_visit(&path, visit_id);
        let owner_id = owner.doctor_id.expect("linked doctor");
        let other = SessionUser::test_as(2, "other", "Other", Role::Doctor, Some(owner_id + 1));
        let unlinked = SessionUser::test(Role::Doctor, None);
        let create_input = || CreatePrescription {
            visit_id,
            doctor_id: Some(owner_id),
            complaints: None,
            diagnosis: Some("Fever".into()),
            advice: None,
            follow_up_on: None,
            items: vec![item("Paracetamol")],
        };

        assert_eq!(
            create(&path, create_input(), &other)
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );
        assert_eq!(
            create(&path, create_input(), &unlinked)
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );

        let created = create(&path, create_input(), &owner).expect("owner create");
        let update_input = || UpdatePrescription {
            doctor_id: Some(owner_id),
            complaints: None,
            diagnosis: Some("Updated".into()),
            advice: None,
            follow_up_on: None,
            items: vec![item("Azithromycin")],
        };
        assert_eq!(
            update(&path, created.prescription.id, update_input(), &other)
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );
        assert_eq!(
            update(&path, created.prescription.id, update_input(), &unlinked)
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );
        assert_eq!(
            delete(&path, created.prescription.id, &other)
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );
        assert_eq!(
            delete(&path, created.prescription.id, &unlinked)
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );

        let details = list_for_visit(&path, visit_id).expect("list");
        assert_eq!(details.len(), 1);
        assert_eq!(details[0].prescription.diagnosis.as_deref(), Some("Fever"));
        assert!(delete(&path, created.prescription.id, &owner).expect("owner delete"));
        assert!(list_for_visit(&path, visit_id).expect("list").is_empty());
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn doctor_cannot_reattribute_a_prescription() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let owner = doctor_scope::linked_doctor_for_visit(&path, visit_id);
        let owner_id = owner.doctor_id.expect("linked doctor");

        let blocked = create(
            &path,
            CreatePrescription {
                visit_id,
                doctor_id: Some(owner_id + 1),
                complaints: None,
                diagnosis: None,
                advice: None,
                follow_up_on: None,
                items: vec![item("Paracetamol")],
            },
            &owner,
        )
        .expect_err("another author");
        assert_eq!(blocked.code(), "FORBIDDEN");

        let created = create(
            &path,
            CreatePrescription {
                visit_id,
                doctor_id: Some(owner_id),
                complaints: None,
                diagnosis: Some("Fever".into()),
                advice: None,
                follow_up_on: None,
                items: vec![item("Paracetamol")],
            },
            &owner,
        )
        .expect("owner prescription");
        let blocked = update(
            &path,
            created.prescription.id,
            UpdatePrescription {
                doctor_id: Some(owner_id + 1),
                complaints: None,
                diagnosis: None,
                advice: None,
                follow_up_on: None,
                items: vec![item("Azithromycin")],
            },
            &owner,
        )
        .expect_err("another author");
        assert_eq!(blocked.code(), "FORBIDDEN");
        let details = list_for_visit(&path, visit_id).expect("list");
        assert_eq!(
            details[0].prescription.doctor_id,
            Some(owner_id),
            "author must not change"
        );
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn creates_updates_and_deletes_prescription_with_items() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let created = create(
            &path,
            CreatePrescription {
                visit_id,
                doctor_id: None,
                complaints: Some("Fever".into()),
                diagnosis: Some("Viral fever".into()),
                advice: Some("Rest".into()),
                follow_up_on: Some("2026-12-01".into()),
                items: vec![item("Paracetamol")],
            },
            &SessionUser::test(Role::Admin, None),
        )
        .expect("create");
        assert_eq!(created.items.len(), 1);
        assert_eq!(created.items[0].medicine_name, "Paracetamol");

        let updated = update(
            &path,
            created.prescription.id,
            UpdatePrescription {
                doctor_id: None,
                complaints: None,
                diagnosis: Some("Typhoid".into()),
                advice: None,
                follow_up_on: None,
                items: vec![item("Azithromycin"), item("ORS")],
            },
            &SessionUser::test(Role::Admin, None),
        )
        .expect("update");
        assert_eq!(updated.items.len(), 2);
        assert_eq!(updated.prescription.diagnosis.as_deref(), Some("Typhoid"));
        assert_eq!(list_for_visit(&path, visit_id).expect("list").len(), 1);
        assert!(delete(
            &path,
            created.prescription.id,
            &SessionUser::test(Role::Admin, None)
        )
        .expect("delete"));
        assert!(list_for_visit(&path, visit_id).expect("list").is_empty());
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn rejects_empty_medicine_name() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let error = create(
            &path,
            CreatePrescription {
                visit_id,
                doctor_id: None,
                complaints: None,
                diagnosis: None,
                advice: None,
                follow_up_on: None,
                items: vec![item("   ")],
            },
            &SessionUser::test(Role::Admin, None),
        )
        .expect_err("invalid item");
        assert!(matches!(error, AppError::Validation(_)));
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn blocks_prescription_on_cancelled_visit() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        visit_service::set_status(
            &path,
            visit_id,
            crate::models::visit::SetVisitStatus {
                status: "cancelled".into(),
            },
            None,
        )
        .expect("cancel");
        let error = create(
            &path,
            CreatePrescription {
                visit_id,
                doctor_id: None,
                complaints: None,
                diagnosis: None,
                advice: None,
                follow_up_on: None,
                items: vec![item("Paracetamol")],
            },
            &SessionUser::test(Role::Admin, None),
        )
        .expect_err("cancelled visit is immutable");
        match error {
            AppError::Domain { code, .. } => assert_eq!(code, "VISIT_CANCELLED"),
            other => panic!("unexpected error: {other:?}"),
        }
        std::fs::remove_file(path).ok();
    }
}
