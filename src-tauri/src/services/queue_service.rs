use std::path::Path;

use chrono::NaiveDate;

use crate::auth::{DESK_ROLES, CONSULT_ROLES, QUEUE_ROLES};
use crate::db::{
    self,
    repositories::{doctor_repo, notification_repo, settings_repo, shift_repo, token_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::notification::CreateDoctorNotification;
use crate::models::queue::{
    IssueToken, QueueDisplay, QueueDisplayItem, QueueQuery, SetTokenStatus, TokenStatus, VisitToken,
};
use crate::models::user::{Role, SessionUser};
use crate::services::audit_service;

pub fn issue(db_path: &Path, actor: &SessionUser, input: IssueToken) -> Result<VisitToken, AppError> {
    require_role(actor, &DESK_ROLES)?;
    validate_id(input.visit_id, "visitId")?;
    validate_id(input.doctor_id, "doctorId")?;
    validate_date(&input.business_date)?;

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let visit = visit_repo::find_summary(&transaction, input.visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {}", input.visit_id)))?;
    if visit.status == "cancelled" {
        return Err(AppError::Domain {
            code: "VISIT_CANCELLED",
            message: "A cancelled visit cannot receive a token".into(),
        });
    }
    let doctor = doctor_repo::find_by_id(&transaction, input.doctor_id)?
        .ok_or_else(|| AppError::NotFound(format!("doctor {}", input.doctor_id)))?;
    if !doctor.active {
        return Err(AppError::Validation("doctor is inactive".into()));
    }
    if !doctor.on_duty {
        return Err(AppError::Domain {
            code: "DOCTOR_NOT_ON_DUTY",
            message: "That doctor is not on duty right now".into(),
        });
    }
    let shift = shift_repo::active(&transaction)?.ok_or_else(|| AppError::Domain {
        code: "SHIFT_CLOSED",
        message: "Open today's shift before assigning a token".into(),
    })?;
    if shift.business_date != input.business_date {
        return Err(AppError::Domain {
            code: "SHIFT_CLOSED",
            message: "The open shift belongs to a different date".into(),
        });
    }
    if visit.shift_id != shift.id {
        return Err(AppError::Validation("visit does not belong to the open shift".into()));
    }
    if token_repo::find_by_visit(&transaction, input.visit_id)?.is_some() {
        return Err(AppError::Domain {
            code: "TOKEN_ALREADY_ISSUED",
            message: "This visit already has a queue token".into(),
        });
    }

    if visit.doctor_id != Some(input.doctor_id) {
        visit_repo::assign_doctor(&transaction, input.visit_id, input.doctor_id)?;
    }
    let number = token_repo::next_number(&transaction, &input.business_date)?;
    let token = token_repo::issue(&transaction, &input, number)?;
    notification_repo::create(
        &transaction,
        &CreateDoctorNotification {
            doctor_id: input.doctor_id,
            token_id: Some(token.id),
            kind: "token_issued".into(),
            title: "New patient assigned".into(),
            body: format!("{} · {}", token.token_label, token.patient_name),
        },
    )?;
    audit_service::record_in(
        &transaction,
        "QUEUE_TOKEN_ISSUED",
        "visit_token",
        Some(&token.id.to_string()),
        &format!("Issued {} for {}", token.token_label, token.patient_name),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    Ok(token)
}

/// Desk staff see the whole queue; doctors are confined to their own tokens.
pub fn list_for(
    db_path: &Path,
    actor: &SessionUser,
    query: QueueQuery,
) -> Result<Vec<VisitToken>, AppError> {
    require_role(actor, &QUEUE_ROLES)?;
    validate_date(&query.business_date)?;
    if actor.role == Role::Doctor {
        let requested = query.doctor_id.ok_or_else(|| AppError::Domain {
            code: "FORBIDDEN",
            message: "Select your doctor profile to view your queue".into(),
        })?;
        require_own_doctor(actor, requested)?;
    }
    token_repo::list(&db::open(db_path)?, &query.business_date, query.doctor_id)
}

/// Atomically moves the oldest waiting token for a doctor into consultation.
pub fn call_next(
    db_path: &Path,
    actor: &SessionUser,
    doctor_id: i64,
    business_date: &str,
) -> Result<Option<VisitToken>, AppError> {
    require_consult_role(actor)?;
    validate_id(doctor_id, "doctorId")?;
    validate_date(business_date)?;
    require_own_doctor(actor, doctor_id)?;

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let Some(token) = token_repo::find_waiting(&transaction, business_date, doctor_id)? else {
        return Ok(None);
    };
    if !token_repo::set_status(
        &transaction,
        token.id,
        TokenStatus::Waiting,
        TokenStatus::InConsult,
    )? {
        return Err(AppError::Domain {
            code: "TOKEN_ALREADY_CALLED",
            message: "Another consultation was called first".into(),
        });
    }
    audit_service::record_in(
        &transaction,
        "QUEUE_TOKEN_CALLED",
        "visit_token",
        Some(&token.id.to_string()),
        &format!("Called {}", token.token_label),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    token_repo::find_by_id(&connection, token.id)
}

pub fn set_status(
    db_path: &Path,
    actor: &SessionUser,
    input: SetTokenStatus,
) -> Result<VisitToken, AppError> {
    validate_id(input.id, "id")?;

    let allowed: &[Role] = match input.status {
        TokenStatus::InConsult | TokenStatus::Done => &CONSULT_ROLES,
        TokenStatus::Skipped | TokenStatus::Cancelled => &DESK_ROLES,
        TokenStatus::Waiting => {
            return Err(AppError::Domain {
                code: "INVALID_TOKEN_TRANSITION",
                message: "A token cannot return to waiting".into(),
            })
        }
    };
    if !allowed.contains(&actor.role) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Your role cannot perform this queue action".into(),
        });
    }

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let token = token_repo::find_by_id(&transaction, input.id)?
        .ok_or_else(|| AppError::NotFound(format!("token {}", input.id)))?;
    require_own_doctor(actor, token.doctor_id)?;

    let from = token.status;
    let valid = matches!(
        (from, input.status),
        (TokenStatus::Waiting, TokenStatus::InConsult | TokenStatus::Skipped | TokenStatus::Cancelled)
            | (TokenStatus::InConsult, TokenStatus::Done)
    );
    if !valid {
        return Err(AppError::Domain {
            code: "INVALID_TOKEN_TRANSITION",
            message: format!(
                "Cannot move a token from {} to {}",
                from.as_str(),
                input.status.as_str()
            ),
        });
    }
    if !token_repo::set_status(&transaction, token.id, from, input.status)? {
        return Err(AppError::Domain {
            code: "TOKEN_ALREADY_CHANGED",
            message: "This token was changed by someone else".into(),
        });
    }
    audit_service::record_in(
        &transaction,
        "QUEUE_TOKEN_STATUS",
        "visit_token",
        Some(&token.id.to_string()),
        &format!(
            "{}: {} → {}",
            token.token_label,
            from.as_str(),
            input.status.as_str()
        ),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    token_repo::find_by_id(&connection, token.id)?
        .ok_or_else(|| AppError::NotFound(format!("token {}", input.id)))
}

/// Unauthenticated read for the waiting-room screen. Never exposes charges.
pub fn display(db_path: &Path, query: QueueQuery) -> Result<QueueDisplay, AppError> {
    validate_date(&query.business_date)?;
    let connection = db::open(db_path)?;
    let show_full_name = settings_repo::get(&connection, "queue.show_full_name")?
        .as_deref()
        .is_some_and(|value| value.eq_ignore_ascii_case("true"));
    let message = settings_repo::get(&connection, "queue.display_message")?
        .unwrap_or_else(|| "Welcome to Bismi Complex Hospital".into());
    let items = token_repo::list(&connection, &query.business_date, query.doctor_id)?
        .into_iter()
        .filter(|token| {
            matches!(
                token.status,
                TokenStatus::Waiting | TokenStatus::InConsult | TokenStatus::Done
            )
        })
        .map(|token| QueueDisplayItem {
            token_label: token.token_label,
            patient_name: if show_full_name {
                token.patient_name
            } else {
                first_name(&token.patient_name).to_owned()
            },
            doctor_name: token.doctor_name,
            status: token.status,
        })
        .collect();
    Ok(QueueDisplay {
        business_date: query.business_date,
        message,
        show_full_name,
        items,
    })
}

fn first_name(name: &str) -> &str {
    name.trim().split_whitespace().next().unwrap_or(name)
}

fn require_consult_role(actor: &SessionUser) -> Result<(), AppError> {
    if CONSULT_ROLES.contains(&actor.role) {
        Ok(())
    } else {
        Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Only doctors and administrators can call patients".into(),
        })
    }
}

fn require_own_doctor(actor: &SessionUser, doctor_id: i64) -> Result<(), AppError> {
    // Desk staff manage the whole queue; doctors only manage their own tokens.
    if matches!(actor.role, Role::Admin | Role::Reception)
        || actor.doctor_id == Some(doctor_id)
    {
        Ok(())
    } else {
        Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "This token belongs to another doctor".into(),
        })
    }
}

fn validate_id(id: i64, label: &str) -> Result<(), AppError> {
    if id <= 0 {
        Err(AppError::Validation(format!("{label} must be positive")))
    } else {
        Ok(())
    }
}

fn validate_date(value: &str) -> Result<(), AppError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("businessDate must be YYYY-MM-DD".into()))?;
    Ok(())
}

fn require_role(actor: &SessionUser, allowed: &[Role]) -> Result<(), AppError> {
    if allowed.contains(&actor.role) {
        Ok(())
    } else {
        Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Your role cannot perform this queue action".into(),
        })
    }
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

    fn path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-queue-test-{nanos}.db"))
    }

    fn actor(role: Role, doctor_id: Option<i64>) -> SessionUser {
        SessionUser {
            id: 1,
            username: "tester".into(),
            full_name: "Tester".into(),
            role,
            staff_id: None,
            doctor_id,
        }
    }

    fn seed(path: &Path) -> (i64, i64) {
        db::run_migrations(path).expect("migrations");
        let doctor = doctor_service::create(
            path,
            CreateDoctor {
                name: "Dr Khan".into(),
                specialty: None,
                default_fee_paise: 0,
            },
        )
        .expect("doctor");
        doctor_service::set_duty(path, &actor(Role::Admin, None), doctor.id, true)
            .expect("duty");
        let shift = shift_service::open(
            path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-27".into(),
                opened_by: Some("tester".into()),
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let patient = patient_service::create_or_find(
            path,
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
        .expect("patient");
        let visit = visit_service::create(
            path,
            crate::models::visit::CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: Some(doctor.id),
                notes: None,
            },
        )
        .expect("visit");
        (doctor.id, visit.id)
    }

    #[test]
    fn tokens_are_sequential_and_cancelled_numbers_are_not_reused() {
        let db_path = path();
        let (doctor_id, visit_id) = seed(&db_path);
        let reception = actor(Role::Reception, None);
        let first = issue(
            &db_path,
            &reception,
            IssueToken {
                visit_id,
                doctor_id,
                business_date: "2026-11-27".into(),
            },
        )
        .expect("first token");
        assert_eq!(first.token_label, "T-001");
        let assigned = visit_service::get(&db_path, visit_id).expect("visit");
        assert_eq!(assigned.visit.doctor_id, Some(doctor_id));
        let notifications = notification_repo::list_for_doctor(
            &db::open(&db_path).expect("open"),
            doctor_id,
        )
        .expect("notifications");
        assert_eq!(notifications.len(), 1);
        assert_eq!(notifications[0].kind, "token_issued");

        let cancelled = set_status(
            &db_path,
            &reception,
            SetTokenStatus {
                id: first.id,
                status: TokenStatus::Cancelled,
            },
        )
        .expect("cancelled");
        assert_eq!(cancelled.status, TokenStatus::Cancelled);

        let shift = shift_service::active(&db_path).expect("shift").expect("active");
        let second_patient = patient_service::create_or_find(
            &db_path,
            CreatePatient {
                name: "Sana".into(),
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
        .expect("second patient");
        let second_visit = visit_service::create(
            &db_path,
            crate::models::visit::CreateVisit {
                shift_id: shift.id,
                patient_id: second_patient.id,
                doctor_id: Some(doctor_id),
                notes: None,
            },
        )
        .expect("second visit");
        let second = issue(
            &db_path,
            &reception,
            IssueToken {
                visit_id: second_visit.id,
                doctor_id,
                business_date: "2026-11-27".into(),
            },
        )
        .expect("second token");
        assert_eq!(second.token_label, "T-002");
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn tokens_require_an_on_duty_doctor_and_the_open_shift() {
        let db_path = path();
        let (doctor_id, visit_id) = seed(&db_path);
        doctor_service::set_duty(&db_path, &actor(Role::Admin, None), doctor_id, false)
            .expect("off duty");
        let error = issue(
            &db_path,
            &actor(Role::Reception, None),
            IssueToken {
                visit_id,
                doctor_id,
                business_date: "2026-11-27".into(),
            },
        )
        .expect_err("off duty doctor cannot be assigned");
        assert_eq!(error.code(), "DOCTOR_NOT_ON_DUTY");
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn strict_transitions_and_role_gates_are_enforced() {
        let db_path = path();
        let (doctor_id, visit_id) = seed(&db_path);
        let reception = actor(Role::Reception, None);
        let doctor = actor(Role::Doctor, Some(doctor_id));
        let other_doctor = actor(Role::Doctor, Some(doctor_id + 100));
        let token = issue(
            &db_path,
            &reception,
            IssueToken {
                visit_id,
                doctor_id,
                business_date: "2026-11-27".into(),
            },
        )
        .expect("token");

        let denied = call_next(&db_path, &reception, doctor_id, "2026-11-27");
        assert_eq!(denied.err().map(|e| e.code()), Some("FORBIDDEN"));
        let denied_other = call_next(&db_path, &other_doctor, doctor_id, "2026-11-27");
        assert_eq!(denied_other.err().map(|e| e.code()), Some("FORBIDDEN"));

        let too_early = set_status(
            &db_path,
            &doctor,
            SetTokenStatus {
                id: token.id,
                status: TokenStatus::Done,
            },
        );
        assert_eq!(
            too_early.err().map(|e| e.code()),
            Some("INVALID_TOKEN_TRANSITION")
        );

        let called = call_next(&db_path, &doctor, doctor_id, "2026-11-27")
            .expect("called")
            .expect("token");
        assert_eq!(called.status, TokenStatus::InConsult);
        let illegal = set_status(
            &db_path,
            &doctor,
            SetTokenStatus {
                id: token.id,
                status: TokenStatus::Cancelled,
            },
        );
        assert_eq!(illegal.err().map(|e| e.code()), Some("FORBIDDEN"));
        let done = set_status(
            &db_path,
            &doctor,
            SetTokenStatus {
                id: token.id,
                status: TokenStatus::Done,
            },
        )
        .expect("done");
        assert_eq!(done.status, TokenStatus::Done);
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn doctors_only_list_their_own_queue() {
        let db_path = path();
        let (doctor_id, visit_id) = seed(&db_path);
        issue(
            &db_path,
            &actor(Role::Reception, None),
            IssueToken {
                visit_id,
                doctor_id,
                business_date: "2026-11-27".into(),
            },
        )
        .expect("token");
        let doctor = actor(Role::Doctor, Some(doctor_id));
        let query = |doctor_id| QueueQuery {
            business_date: "2026-11-27".into(),
            doctor_id,
        };

        let own = list_for(&db_path, &doctor, query(Some(doctor_id))).expect("own queue");
        assert_eq!(own.len(), 1);
        assert_eq!(own[0].doctor_id, doctor_id);

        let other = list_for(&db_path, &doctor, query(Some(doctor_id + 100)));
        assert_eq!(other.err().map(|error| error.code()), Some("FORBIDDEN"));
        let missing = list_for(&db_path, &doctor, query(None));
        assert_eq!(missing.err().map(|error| error.code()), Some("FORBIDDEN"));

        let desk = list_for(&db_path, &actor(Role::Reception, None), query(None)).expect("desk queue");
        assert_eq!(desk.len(), 1);
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn public_display_shortens_names_by_default() {
        let db_path = path();
        let (doctor_id, visit_id) = seed(&db_path);
        issue(
            &db_path,
            &actor(Role::Reception, None),
            IssueToken {
                visit_id,
                doctor_id,
                business_date: "2026-11-27".into(),
            },
        )
        .expect("token");
        let public = display(
            &db_path,
            QueueQuery {
                business_date: "2026-11-27".into(),
                doctor_id: None,
            },
        )
        .expect("display");
        assert!(!public.show_full_name);
        assert_eq!(public.items[0].patient_name, "Ayesha");
        assert!(public.items[0].token_label.starts_with("T-"));
        std::fs::remove_file(db_path).ok();
    }
}
