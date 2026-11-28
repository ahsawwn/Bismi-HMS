//! The 15-second desk flow: register the visit and issue its token together.
//! Both writes share one transaction, so a failed token issue never leaves an
//! orphaned visit behind.

use std::path::Path;

use crate::auth::DESK_ROLES;
use crate::db::{self, repositories::shift_repo};
use crate::errors::AppError;
use crate::models::queue::IssueToken;
use crate::models::reception::{NewReceptionVisit, ReceptionVisitResult};
use crate::models::user::SessionUser;
use crate::models::visit::CreateVisit;
use crate::services::{audit_service, queue_service, visit_service};

pub fn create(
    db_path: &Path,
    actor: &SessionUser,
    input: NewReceptionVisit,
) -> Result<ReceptionVisitResult, AppError> {
    if !DESK_ROLES.contains(&actor.role) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Your role cannot register patients at the desk".into(),
        });
    }

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let shift = shift_repo::active(&transaction)?.ok_or_else(|| AppError::Domain {
        code: "SHIFT_CLOSED",
        message: "Open a shift before registering a visit".into(),
    })?;
    let visit = visit_service::create_in(
        &transaction,
        &CreateVisit {
            shift_id: shift.id,
            patient_id: input.patient_id,
            doctor_id: Some(input.doctor_id),
            notes: input.notes,
        },
    )?;
    let token = queue_service::issue_in(
        &transaction,
        actor,
        &IssueToken {
            visit_id: visit.id,
            doctor_id: input.doctor_id,
            business_date: shift.business_date,
        },
    )?;
    audit_service::record_in(
        &transaction,
        "visit.create",
        "visit",
        Some(&visit.id.to_string()),
        &format!("Registered {} for {}", visit.patient_name, token.token_label),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    Ok(ReceptionVisitResult { visit, token })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::db;
    use crate::models::doctor::CreateDoctor;
    use crate::models::patient::CreatePatient;
    use crate::models::shift::OpenShift;
    use crate::models::user::Role;
    use crate::services::{doctor_service, patient_service, shift_service, visit_service};

    use super::*;

    fn actor(role: Role) -> SessionUser {
        SessionUser {
            id: 1,
            username: "tester".into(),
            full_name: "Tester".into(),
            role,
            staff_id: None,
            doctor_id: None,
        }
    }

    fn patient(db_path: &Path) -> i64 {
        patient_service::create_or_find(
            db_path,
            CreatePatient {
                name: "Ayesha Khan".into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: Some(patient_service::WALK_IN_REASON.into()),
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
        .expect("patient")
        .id
    }

    fn doctor(db_path: &Path, on_duty: bool) -> i64 {
        let admin = actor(Role::Admin);
        let doctor = doctor_service::create(
            db_path,
            CreateDoctor {
                name: "Dr Ahmed".into(),
                specialty: Some("General Medicine".into()),
                default_fee_paise: 50_000,
            },
        )
        .expect("doctor");
        doctor_service::set_duty(db_path, &admin, doctor.id, on_duty).expect("duty");
        doctor.id
    }

    fn open_shift(db_path: &Path) {
        shift_service::open(
            db_path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-28".into(),
                opened_by: Some("tester".into()),
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
    }

    fn test_db() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-reception-{nanos}.db"))
    }

    #[test]
    fn creates_a_visit_and_token_in_one_step() {
        let db_path = test_db();
        db::run_migrations(&db_path).expect("migrations");
        open_shift(&db_path);
        let patient_id = patient(&db_path);
        let doctor_id = doctor(&db_path, true);
        let result = create(
            &db_path,
            &actor(Role::Reception),
            NewReceptionVisit {
                patient_id,
                doctor_id,
                notes: Some("Walk-in".into()),
            },
        )
        .expect("reception visit");
        assert_eq!(result.visit.doctor_id, Some(doctor_id));
        assert_eq!(result.token.visit_id, result.visit.id);
        assert_eq!(result.token.token_label, "T-001");
        assert_eq!(visit_service::list(&db_path, None).expect("visits").len(), 1);
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn a_failed_token_issue_rolls_back_the_visit() {
        let db_path = test_db();
        db::run_migrations(&db_path).expect("migrations");
        open_shift(&db_path);
        let patient_id = patient(&db_path);
        let doctor_id = doctor(&db_path, false);
        let error = create(
            &db_path,
            &actor(Role::Reception),
            NewReceptionVisit {
                patient_id,
                doctor_id,
                notes: None,
            },
        )
        .expect_err("doctor is off duty");
        assert_eq!(error.code(), "DOCTOR_NOT_ON_DUTY");
        assert!(visit_service::list(&db_path, None).expect("visits").is_empty());
        std::fs::remove_file(db_path).ok();
    }
}
