use std::path::Path;

use chrono::{Local, NaiveDate};

use crate::db::{
    self,
    repositories::{consultation_repo, doctor_repo, lab_repo, token_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::consultation::{Consultation, LabReadiness, PrintReadiness, SaveConsultation};
use crate::models::queue::TokenStatus;
use crate::models::user::{Role, SessionUser};
use crate::services::{audit_service, catalog_service, doctor_scope, visit_service};

pub fn get(db_path: &Path, visit_id: i64) -> Result<Option<Consultation>, AppError> {
    if visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    consultation_repo::find_by_visit(&db::open(db_path)?, visit_id)
}

pub fn get_for(
    db_path: &Path,
    visit_id: i64,
    actor: &SessionUser,
) -> Result<Option<Consultation>, AppError> {
    doctor_scope::ensure_visit_read(&db::open(db_path)?, actor, visit_id)?;
    get(db_path, visit_id)
}

pub fn save(
    db_path: &Path,
    actor: &SessionUser,
    input: SaveConsultation,
) -> Result<Consultation, AppError> {
    if !matches!(actor.role, Role::Admin | Role::Doctor) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Only doctors and administrators can record consultations".into(),
        });
    }
    if input.visit_id <= 0 || input.doctor_id <= 0 {
        return Err(AppError::Validation(
            "visitId and doctorId must be positive".into(),
        ));
    }
    if actor.role == Role::Doctor && actor.doctor_id != Some(input.doctor_id) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "This consultation belongs to another doctor".into(),
        });
    }
    validate_optional(&input.chief_complaints, 1000, "chiefComplaints")?;
    validate_optional(&input.examination_notes, 2000, "examinationNotes")?;
    validate_optional(&input.diagnosis, 1000, "diagnosis")?;
    validate_optional(&input.advice, 2000, "advice")?;
    validate_optional(&input.red_flags, 1000, "redFlags")?;
    validate_date(input.follow_up_on.as_deref())?;

    let mut connection = db::open(db_path)?;
    doctor_scope::ensure_visit_access(&connection, actor, input.visit_id)?;
    if visit_repo::find_summary(&connection, input.visit_id)?.is_none() {
        return Err(AppError::NotFound(format!("visit {}", input.visit_id)));
    }
    visit_service::assert_not_cancelled_on(&connection, input.visit_id)?;
    let doctor = doctor_repo::find_by_id(&connection, input.doctor_id)?
        .ok_or_else(|| AppError::NotFound(format!("doctor {}", input.doctor_id)))?;
    if !doctor.active {
        return Err(AppError::Validation("doctor is inactive".into()));
    }
    let completed_at = input
        .complete
        .then(|| Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
    let transaction = connection.transaction()?;
    let consultation = consultation_repo::save(&transaction, &input, completed_at.as_deref())?
        .ok_or_else(|| AppError::Domain {
            code: "CONSULTATION_COMPLETED",
            message: "A completed consultation cannot be changed".into(),
        })?;
    if input.complete {
        catalog_service::suggestions::learn_in(&transaction, &input)?;
        if let Some(token) = token_repo::find_by_visit(&transaction, input.visit_id)? {
            if token.status == TokenStatus::InConsult
                && !token_repo::set_status(
                    &transaction,
                    token.id,
                    TokenStatus::InConsult,
                    TokenStatus::Done,
                )?
            {
                return Err(AppError::Domain {
                    code: "TOKEN_ALREADY_CHANGED",
                    message: "This token was changed by someone else".into(),
                });
            }
        }
        audit_service::record_in(
            &transaction,
            "CONSULTATION_COMPLETED",
            "consultation",
            Some(&consultation.id.to_string()),
            &format!(
                "Consultation completed for visit {} by {}",
                input.visit_id, actor.username
            ),
            Some(&actor.username),
        )?;
    } else {
        audit_service::record_in(
            &transaction,
            "CONSULTATION_SAVED",
            "consultation",
            Some(&consultation.id.to_string()),
            &format!("Consultation saved for visit {}", input.visit_id),
            Some(&actor.username),
        )?;
    }
    transaction.commit()?;
    Ok(consultation)
}

/// Print readiness is derived data: consult signed off and every non-refused
/// lab item finished. It never mutates state and exposes no billing amounts.
pub fn readiness(db_path: &Path, visit_id: i64) -> Result<PrintReadiness, AppError> {
    if visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    let connection = db::open(db_path)?;
    let consultation = consultation_repo::find_by_visit(&connection, visit_id)?;
    let consultation_completed = consultation
        .as_ref()
        .and_then(|item| item.completed_at.as_deref())
        .is_some();
    let mut blockers = Vec::new();
    if !consultation_completed {
        blockers.push("Consultation is not completed".to_owned());
    }

    let mut lab = Vec::new();
    for order in lab_repo::list_visit_orders(&connection, visit_id)? {
        if order.status == "cancelled" {
            continue;
        }
        for item in order.items {
            let refused = item.refused_at.is_some();
            let complete = refused || item.completed_at.is_some();
            let status = if refused {
                "refused"
            } else if complete {
                "completed"
            } else {
                "pending"
            }
            .to_owned();
            if !complete {
                blockers.push(format!("Lab test {} is pending", item.test_name));
            }
            lab.push(LabReadiness {
                order_id: order.id,
                test_name: item.test_name,
                status,
                refused,
                complete,
            });
        }
    }

    Ok(PrintReadiness {
        visit_id,
        ready: blockers.is_empty(),
        consultation_completed,
        blockers,
        lab,
    })
}

/// Scoped variant for clinical clients; desk/report callers use `readiness`.
pub fn readiness_for(
    db_path: &Path,
    visit_id: i64,
    actor: &SessionUser,
) -> Result<PrintReadiness, AppError> {
    doctor_scope::ensure_visit_access(&db::open(db_path)?, actor, visit_id)?;
    readiness(db_path, visit_id)
}

pub fn assert_ready(db_path: &Path, visit_id: i64) -> Result<(), AppError> {
    let state = readiness(db_path, visit_id)?;
    if state.ready {
        Ok(())
    } else {
        Err(AppError::Domain {
            code: "PRINT_NOT_READY",
            message: format!("Print packet is not ready: {}", state.blockers.join("; ")),
        })
    }
}

fn validate_optional(value: &Option<String>, max: usize, label: &str) -> Result<(), AppError> {
    if value.as_deref().is_some_and(|text| text.len() > max) {
        Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )))
    } else {
        Ok(())
    }
}

fn validate_date(value: Option<&str>) -> Result<(), AppError> {
    if let Some(value) = value {
        NaiveDate::parse_from_str(value, "%Y-%m-%d")
            .map_err(|_| AppError::Validation("followUpOn must be YYYY-MM-DD".into()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::db::repositories::token_repo;
    use crate::models::doctor::CreateDoctor;
    use crate::models::patient::CreatePatient;
    use crate::models::queue::IssueToken;
    use crate::models::shift::OpenShift;
    use crate::models::user::Role;
    use crate::models::visit::CreateVisit;
    use crate::services::{
        doctor_service, patient_service, queue_service, shift_service, visit_service,
    };

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-consult-test-{nanos}.db"))
    }

    fn actor(role: Role, doctor_id: Option<i64>) -> SessionUser {
        let username = match role {
            Role::Doctor => "doctor",
            Role::Lab => "lab",
            _ => "admin",
        };
        SessionUser::test_as(1, username, "Test User", role, doctor_id)
    }

    fn seed(path: &Path) -> (i64, i64) {
        db::run_migrations(path).expect("migrations");
        let doctor = doctor_service::create(
            path,
            CreateDoctor {
                name: "Dr. Rao".into(),
                specialty: Some("General".into()),
                default_fee_paise: 30_000,
                specialty_detail: None,
            },
        )
        .expect("doctor");
        doctor_service::set_duty(
            path,
            &crate::services::events::EventBus::new(),
            &actor(Role::Admin, None),
            doctor.id,
            true,
            None,
        )
        .expect("duty");
        let patient = patient_service::create_or_find(
            path,
            CreatePatient {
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
        let visit = visit_service::create(
            path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: Some(doctor.id),
                notes: None,
            },
        )
        .expect("visit");
        (doctor.id, visit.id)
    }

    fn new_input(visit_id: i64, doctor_id: i64, complete: bool) -> SaveConsultation {
        SaveConsultation {
            visit_id,
            doctor_id,
            chief_complaints: Some("Fever".into()),
            examination_notes: Some("Temperature 38C".into()),
            diagnosis: Some("Viral fever".into()),
            advice: Some("Rest and fluids".into()),
            follow_up_on: Some("2026-11-30".into()),
            red_flags: None,
            complete,
        }
    }

    #[test]
    fn completing_consultation_closes_token_and_marks_packet_ready() {
        let path = test_db_path();
        let (doctor_id, visit_id) = seed(&path);
        let reception = actor(Role::Reception, None);
        let doctor = actor(Role::Doctor, Some(doctor_id));
        queue_service::issue(
            &path,
            &reception,
            IssueToken {
                visit_id,
                doctor_id,
                business_date: "2026-11-26".into(),
            },
        )
        .expect("token");
        queue_service::call_next(&path, &doctor, doctor_id, "2026-11-26").expect("call");

        let before = readiness(&path, visit_id).expect("readiness");
        assert!(!before.ready);
        assert_eq!(before.blockers.len(), 1);

        let saved = save(&path, &doctor, new_input(visit_id, doctor_id, true)).expect("save");
        assert!(saved.completed_at.is_some());
        let token = token_repo::find_by_visit(&db::open(&path).expect("connection"), visit_id)
            .expect("token")
            .expect("token exists");
        assert_eq!(token.status, TokenStatus::Done);

        let after = readiness(&path, visit_id).expect("readiness");
        assert!(after.ready);
        assert!(after.blockers.is_empty());
        assert!(after.consultation_completed);
        assert_eq!(
            save(&path, &doctor, new_input(visit_id, doctor_id, true))
                .err()
                .map(|error| error.code()),
            Some("CONSULTATION_COMPLETED")
        );
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn doctors_cannot_save_consultation_on_another_visit() {
        let path = test_db_path();
        let (doctor_id, visit_id) = seed(&path);
        let other = doctor_service::create(
            &path,
            CreateDoctor {
                name: "Dr. Other".into(),
                specialty: None,
                default_fee_paise: 0,
                specialty_detail: None,
            },
        )
        .expect("other doctor");
        let other_actor = actor(Role::Doctor, Some(other.id));
        assert_eq!(
            save(&path, &other_actor, new_input(visit_id, other.id, false))
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );
        assert!(get(&path, visit_id).expect("consultation").is_none());
        let unlinked = actor(Role::Doctor, None);
        assert_eq!(
            save(&path, &unlinked, new_input(visit_id, doctor_id, false))
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn print_readiness_is_scoped_to_the_visit_owner() {
        let path = test_db_path();
        let (doctor_id, visit_id) = seed(&path);
        let owner = actor(Role::Doctor, Some(doctor_id));
        assert!(readiness_for(&path, visit_id, &owner).is_ok());
        let other = actor(Role::Doctor, Some(doctor_id + 1));
        assert_eq!(
            readiness_for(&path, visit_id, &other)
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn clinical_roles_cannot_record_consultations_for_other_doctors() {
        let path = test_db_path();
        let (doctor_id, visit_id) = seed(&path);
        let lab = actor(Role::Lab, None);
        assert_eq!(
            save(&path, &lab, new_input(visit_id, doctor_id, false))
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );
        let other = actor(Role::Doctor, Some(doctor_id + 1));
        assert_eq!(
            save(&path, &other, new_input(visit_id, doctor_id, false))
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );
        std::fs::remove_file(path).ok();
    }

    /// No UI sends `redFlags` yet, so a draft save omitting it must never silently clear a
    /// previously saved value (`consultation_repo::save`'s `COALESCE` guard).
    #[test]
    fn a_save_that_omits_red_flags_does_not_clear_a_previously_saved_value() {
        let path = test_db_path();
        let (doctor_id, visit_id) = seed(&path);
        let doctor = actor(Role::Doctor, Some(doctor_id));

        let mut with_flags = new_input(visit_id, doctor_id, false);
        with_flags.red_flags = Some("Return if fever persists beyond 3 days".into());
        let saved = save(&path, &doctor, with_flags).expect("first save");
        assert_eq!(
            saved.red_flags.as_deref(),
            Some("Return if fever persists beyond 3 days")
        );

        // A later draft save (e.g. the doctor editing another field) that omits red_flags.
        let mut later = new_input(visit_id, doctor_id, false);
        later.red_flags = None;
        later.diagnosis = Some("Viral fever, improving".into());
        let saved = save(&path, &doctor, later).expect("second save");
        assert_eq!(
            saved.red_flags.as_deref(),
            Some("Return if fever persists beyond 3 days"),
            "omitting redFlags on a later save must not null out the previously saved value"
        );
        assert_eq!(saved.diagnosis.as_deref(), Some("Viral fever, improving"));
        std::fs::remove_file(path).ok();
    }
}
