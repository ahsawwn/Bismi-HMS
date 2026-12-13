use std::path::Path;

use chrono::NaiveDate;
use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{
        doctor_repo, notification_repo, settings_repo, shift_repo, token_repo, visit_repo,
    },
};
use crate::errors::AppError;
use crate::models::notification::CreateDoctorNotification;
use crate::models::queue::{
    CancelTokenInput, IssueToken, QueueDisplay, QueueDisplayItem, QueueGroup, QueueQuery,
    SetTokenStatus, TokenStatus, VisitToken,
};
use crate::models::user::{Role, SessionUser};
use crate::services::{audit_service, visit_service};

const DESK_PROFILES: [Role; 2] = [Role::Admin, Role::Reception];
const QUEUE_PROFILES: [Role; 3] = [Role::Admin, Role::Reception, Role::Doctor];
const CONSULT_PROFILES: [Role; 2] = [Role::Admin, Role::Doctor];

pub fn issue(
    db_path: &Path,
    actor: &SessionUser,
    input: IssueToken,
) -> Result<VisitToken, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let token = issue_in(&transaction, actor, &input)?;
    transaction.commit()?;
    Ok(token)
}

/// Transaction-safe primitive shared with the combined reception flow.
pub fn issue_in(
    connection: &Connection,
    actor: &SessionUser,
    input: &IssueToken,
) -> Result<VisitToken, AppError> {
    require_role(actor, &DESK_PROFILES)?;
    validate_id(input.visit_id, "visitId")?;
    validate_id(input.doctor_id, "doctorId")?;
    validate_date(&input.business_date)?;

    let visit = visit_repo::find_summary(connection, input.visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {}", input.visit_id)))?;
    if visit.status == "cancelled" {
        return Err(AppError::Domain {
            code: "VISIT_CANCELLED",
            message: "A cancelled visit cannot receive a token".into(),
        });
    }
    let doctor = doctor_repo::find_by_id(connection, input.doctor_id)?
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
    // Shifts are per user now: the token follows the visit's own shift, which
    // must still be open and on the requested date.
    let shift = shift_repo::find_by_id(connection, visit.shift_id)?
        .filter(|shift| shift.closed_at.is_none())
        .ok_or_else(|| AppError::Domain {
            code: "SHIFT_CLOSED",
            message: "Open today's shift before assigning a token".into(),
        })?;
    if shift.business_date != input.business_date {
        return Err(AppError::Domain {
            code: "SHIFT_CLOSED",
            message: "The open shift belongs to a different date".into(),
        });
    }
    if token_repo::find_by_visit(connection, input.visit_id)?.is_some() {
        return Err(AppError::Domain {
            code: "TOKEN_ALREADY_ISSUED",
            message: "This visit already has a queue token".into(),
        });
    }

    if visit.doctor_id != Some(input.doctor_id) {
        visit_repo::assign_doctor(connection, input.visit_id, input.doctor_id)?;
    }
    let number = token_repo::next_number(connection, &input.business_date, input.doctor_id)?;
    let token = token_repo::issue(connection, input, number)?;
    notification_repo::create(
        connection,
        &CreateDoctorNotification {
            doctor_id: input.doctor_id,
            token_id: Some(token.id),
            kind: "token_issued".into(),
            title: "New patient assigned".into(),
            body: format!("{} · {}", token.token_label, token.patient_name),
        },
    )?;
    audit_service::record_in(
        connection,
        "QUEUE_TOKEN_ISSUED",
        "visit_token",
        Some(&token.id.to_string()),
        &format!("Issued {} for {}", token.token_label, token.patient_name),
        Some(&actor.username),
    )?;
    Ok(token)
}

/// Desk staff see the whole queue; doctors are confined to their own tokens.
pub fn list_for(
    db_path: &Path,
    actor: &SessionUser,
    query: QueueQuery,
) -> Result<Vec<VisitToken>, AppError> {
    require_role(actor, &QUEUE_PROFILES)?;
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
    // Re-calling an in-consult token is idempotent: the hospital re-announces
    // the same patient instead of pulling the next one while they are arriving.
    if let Some(current) = token_repo::find_in_consult(&transaction, business_date, doctor_id)? {
        token_repo::touch_called_at(&transaction, current.id)?;
        audit_service::record_in(
            &transaction,
            "token.recall",
            "visit_token",
            Some(&current.id.to_string()),
            &format!("Recalled {}", current.token_label),
            Some(&actor.username),
        )?;
        transaction.commit()?;
        return token_repo::find_by_id(&connection, current.id);
    }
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
        "token.call",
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
        TokenStatus::InConsult | TokenStatus::Done => &CONSULT_PROFILES,
        TokenStatus::Skipped | TokenStatus::Cancelled => &DESK_PROFILES,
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
        (
            TokenStatus::Waiting,
            TokenStatus::InConsult | TokenStatus::Skipped | TokenStatus::Cancelled
        ) | (TokenStatus::InConsult, TokenStatus::Done)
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

/// Re-announces the current in-consult token without changing its state.
pub fn recall(db_path: &Path, actor: &SessionUser, token_id: i64) -> Result<VisitToken, AppError> {
    require_consult_role(actor)?;
    validate_id(token_id, "id")?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let token = token_repo::find_by_id(&transaction, token_id)?
        .ok_or_else(|| AppError::NotFound(format!("token {token_id}")))?;
    require_own_doctor(actor, token.doctor_id)?;
    if token.status != TokenStatus::InConsult {
        return Err(AppError::Domain {
            code: "INVALID_TOKEN_TRANSITION",
            message: "Only the in-consult token can be recalled".into(),
        });
    }
    token_repo::touch_called_at(&transaction, token.id)?;
    audit_service::record_in(
        &transaction,
        "token.recall",
        "visit_token",
        Some(&token.id.to_string()),
        &format!("Recalled {}", token.token_label),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    token_repo::find_by_id(&connection, token.id)?
        .ok_or_else(|| AppError::NotFound(format!("token {token_id}")))
}

/// Doctor/admin only: closes the current consultation.
pub fn mark_done(
    db_path: &Path,
    actor: &SessionUser,
    token_id: i64,
) -> Result<VisitToken, AppError> {
    transition(
        db_path,
        actor,
        token_id,
        TokenStatus::Done,
        &CONSULT_PROFILES,
        "token.done",
    )
}

/// Desk only: moves a waiting token aside without losing its number.
pub fn skip(db_path: &Path, actor: &SessionUser, token_id: i64) -> Result<VisitToken, AppError> {
    transition(
        db_path,
        actor,
        token_id,
        TokenStatus::Skipped,
        &DESK_PROFILES,
        "token.skip",
    )
}

/// Desk only: puts a skipped token back into the waiting lane.
pub fn unskip(db_path: &Path, actor: &SessionUser, token_id: i64) -> Result<VisitToken, AppError> {
    transition(
        db_path,
        actor,
        token_id,
        TokenStatus::Waiting,
        &DESK_PROFILES,
        "token.unskip",
    )
}

/// Desk only: cancels the token, its visit and every unpaid charge.
pub fn cancel(
    db_path: &Path,
    actor: &SessionUser,
    input: CancelTokenInput,
) -> Result<VisitToken, AppError> {
    validate_id(input.id, "id")?;
    if input.reason.trim().is_empty() {
        return Err(AppError::Validation("reason is required".into()));
    }
    require_role(actor, &DESK_PROFILES)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let token = token_repo::find_by_id(&transaction, input.id)?
        .ok_or_else(|| AppError::NotFound(format!("token {}", input.id)))?;
    if token.status != TokenStatus::Waiting {
        return Err(AppError::Domain {
            code: "INVALID_TOKEN_TRANSITION",
            message: "Only a waiting token can be cancelled".into(),
        });
    }
    // An invoiced visit or finalized day is frozen even if the token still waits.
    visit_service::assert_day_mutable(&transaction, token.visit_id)?;
    if !token_repo::set_status(
        &transaction,
        token.id,
        TokenStatus::Waiting,
        TokenStatus::Cancelled,
    )? {
        return Err(AppError::Domain {
            code: "TOKEN_ALREADY_CHANGED",
            message: "This token was changed by someone else".into(),
        });
    }
    visit_repo::set_status(&transaction, token.visit_id, "cancelled")?;
    audit_service::record_in(
        &transaction,
        "visit.cancel",
        "visit",
        Some(&token.visit_id.to_string()),
        &format!(
            "Cancelled visit {} with token {}: {}",
            token.visit_id,
            token.token_label,
            input.reason.trim()
        ),
        Some(&actor.username),
    )?;
    if let Some(detail) = visit_repo::find_detail(&transaction, token.visit_id)? {
        for charge in detail.charges {
            if charge.voided_at.is_some() {
                continue;
            }
            if charge.paid_paise > 0 {
                // Money received stays on the ledger; cancelling a visit must
                // not silently erase income that was already recorded.
                continue;
            }
            if !visit_repo::void_charge(&transaction, charge.id, &input.reason)? {
                return Err(AppError::Domain {
                    code: "CHARGE_ALREADY_CHANGED",
                    message: "A charge was changed by someone else".into(),
                });
            }
            audit_service::record_in(
                &transaction,
                "visit_charge.void",
                "visit_charge",
                Some(&charge.id.to_string()),
                &format!(
                    "Voided {} charge of {} paisa on visit {}: {}",
                    charge.category, charge.amount_paise, charge.visit_id, input.reason
                ),
                Some(&actor.username),
            )?;
        }
    }
    audit_service::record_in(
        &transaction,
        "token.cancel",
        "visit_token",
        Some(&token.id.to_string()),
        &format!("Cancelled {}: {}", token.token_label, input.reason.trim()),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    token_repo::find_by_id(&connection, token.id)?
        .ok_or_else(|| AppError::NotFound(format!("token {}", input.id)))
}

fn transition(
    db_path: &Path,
    actor: &SessionUser,
    token_id: i64,
    target: TokenStatus,
    allowed: &[Role],
    event: &'static str,
) -> Result<VisitToken, AppError> {
    validate_id(token_id, "id")?;
    require_role(actor, allowed)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let token = token_repo::find_by_id(&transaction, token_id)?
        .ok_or_else(|| AppError::NotFound(format!("token {token_id}")))?;
    require_own_doctor(actor, token.doctor_id)?;
    let from = token.status;
    let valid = matches!(
        (from, target),
        (TokenStatus::Waiting, TokenStatus::Skipped)
            | (TokenStatus::Skipped, TokenStatus::Waiting)
            | (TokenStatus::InConsult, TokenStatus::Done)
    );
    if !valid {
        return Err(AppError::Domain {
            code: "INVALID_TOKEN_TRANSITION",
            message: format!(
                "Cannot move a token from {} to {}",
                from.as_str(),
                target.as_str()
            ),
        });
    }
    if !token_repo::set_status(&transaction, token.id, from, target)? {
        return Err(AppError::Domain {
            code: "TOKEN_ALREADY_CHANGED",
            message: "This token was changed by someone else".into(),
        });
    }
    audit_service::record_in(
        &transaction,
        event,
        "visit_token",
        Some(&token.id.to_string()),
        &format!(
            "{}: {} → {}",
            token.token_label,
            from.as_str(),
            target.as_str()
        ),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    token_repo::find_by_id(&connection, token.id)?
        .ok_or_else(|| AppError::NotFound(format!("token {token_id}")))
}

/// One query for tokens plus one for on-duty doctors; grouping happens in Rust.
pub fn grouped(
    db_path: &Path,
    actor: &SessionUser,
    business_date: &str,
) -> Result<Vec<QueueGroup>, AppError> {
    require_role(actor, &QUEUE_PROFILES)?;
    validate_date(business_date)?;
    let connection = db::open(db_path)?;
    let mut groups: Vec<QueueGroup> = doctor_repo::list(&connection)?
        .into_iter()
        .filter(|doctor| doctor.active)
        .map(|doctor| QueueGroup {
            doctor_id: doctor.id,
            doctor_name: doctor.name,
            specialty: doctor.specialty,
            waiting: Vec::new(),
            in_consult: None,
            recently_done: Vec::new(),
            skipped: Vec::new(),
        })
        .collect();
    let doctor_filter = if actor.role == Role::Doctor {
        Some(actor.doctor_id.ok_or_else(|| AppError::Domain {
            code: "FORBIDDEN",
            message: "Select your doctor profile to view your queue".into(),
        })?)
    } else {
        None
    };
    for token in token_repo::list(&connection, business_date, doctor_filter)? {
        let Some(group) = groups
            .iter_mut()
            .find(|group| group.doctor_id == token.doctor_id)
        else {
            continue;
        };
        match token.status {
            TokenStatus::Waiting => group.waiting.push(token),
            TokenStatus::InConsult => group.in_consult = Some(token),
            TokenStatus::Done => group.recently_done.push(token),
            TokenStatus::Skipped => group.skipped.push(token),
            TokenStatus::Cancelled => {}
        }
    }
    for group in &mut groups {
        if group.recently_done.len() > 3 {
            let keep = group.recently_done.len() - 3;
            group.recently_done.drain(0..keep);
        }
    }
    groups.retain(|group| {
        !group.waiting.is_empty()
            || group.in_consult.is_some()
            || !group.recently_done.is_empty()
            || !group.skipped.is_empty()
    });
    Ok(groups)
}

/// Unauthenticated read for the waiting-room screen. Never exposes charges.
pub fn display(db_path: &Path, query: QueueQuery) -> Result<QueueDisplay, AppError> {
    validate_date(&query.business_date)?;
    let connection = db::open(db_path)?;
    // The dedicated display setting wins; `queue.show_full_name` remains the
    // fallback for older databases that only seeded the desk-level key.
    let show_full_name = settings_repo::get(&connection, "queue.display_show_full_name")?
        .or_else(|| {
            settings_repo::get(&connection, "queue.show_full_name")
                .ok()
                .flatten()
        })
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
    name.split_whitespace().next().unwrap_or(name)
}

fn require_consult_role(actor: &SessionUser) -> Result<(), AppError> {
    if CONSULT_PROFILES.contains(&actor.role) {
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
    if matches!(actor.role, Role::Admin | Role::Reception) || actor.doctor_id == Some(doctor_id) {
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
        SessionUser::test(role, doctor_id)
    }

    fn seed(path: &Path) -> (i64, i64) {
        db::run_migrations(path).expect("migrations");
        let doctor = doctor_service::create(
            path,
            CreateDoctor {
                name: "Dr Khan".into(),
                specialty: None,
                default_fee_paise: 0,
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
        let notifications =
            notification_repo::list_for_doctor(&db::open(&db_path).expect("open"), doctor_id)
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

        let shift = shift_service::active(&db_path)
            .expect("shift")
            .expect("active");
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

        let other_doctor = doctor_service::create(
            &db_path,
            CreateDoctor {
                name: "Dr Raza".into(),
                specialty: None,
                default_fee_paise: 0,
                specialty_detail: None,
            },
        )
        .expect("other doctor");
        doctor_service::set_duty(
            &db_path,
            &crate::services::events::EventBus::new(),
            &actor(Role::Admin, None),
            other_doctor.id,
            true,
            None,
        )
        .expect("other duty");
        let other_visit = visit_service::create(
            &db_path,
            crate::models::visit::CreateVisit {
                shift_id: shift.id,
                patient_id: second_patient.id,
                doctor_id: Some(other_doctor.id),
                notes: None,
            },
        )
        .expect("other visit");
        let other = issue(
            &db_path,
            &reception,
            IssueToken {
                visit_id: other_visit.id,
                doctor_id: other_doctor.id,
                business_date: "2026-11-27".into(),
            },
        )
        .expect("other doctor's first token");
        assert_eq!(other.token_label, "T-001");
        assert_eq!(other.doctor_id, other_doctor.id);
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn tokens_require_an_on_duty_doctor_and_the_open_shift() {
        let db_path = path();
        let (doctor_id, visit_id) = seed(&db_path);
        doctor_service::set_duty(
            &db_path,
            &crate::services::events::EventBus::new(),
            &actor(Role::Admin, None),
            doctor_id,
            false,
            None,
        )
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

        let desk =
            list_for(&db_path, &actor(Role::Reception, None), query(None)).expect("desk queue");
        assert_eq!(desk.len(), 1);
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn grouped_board_never_serializes_billing_fields() {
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
        let groups = grouped(
            &db_path,
            &actor(Role::Doctor, Some(doctor_id)),
            "2026-11-27",
        )
        .expect("grouped board");
        let payload = serde_json::to_string(&groups).expect("serialize");
        assert!(!payload.to_lowercase().contains("paise"));
        assert!(!payload.to_lowercase().contains("fee"));
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn expanded_actions_enforce_roles_and_cancel_clears_unpaid_charges() {
        let db_path = path();
        let (doctor_id, visit_id) = seed(&db_path);
        let reception = actor(Role::Reception, None);
        let doctor = actor(Role::Doctor, Some(doctor_id));
        let first = issue(
            &db_path,
            &reception,
            IssueToken {
                visit_id,
                doctor_id,
                business_date: "2026-11-27".into(),
            },
        )
        .expect("token");
        assert_eq!(
            recall(&db_path, &reception, first.id)
                .err()
                .map(|e| e.code()),
            Some("FORBIDDEN")
        );
        let called = call_next(&db_path, &doctor, doctor_id, "2026-11-27")
            .expect("call")
            .expect("token");
        let recalled = recall(&db_path, &doctor, first.id).expect("recall");
        assert_eq!(recalled.id, called.id);
        assert_eq!(recalled.status, TokenStatus::InConsult);
        let recalled_again = call_next(&db_path, &doctor, doctor_id, "2026-11-27")
            .expect("idempotent call")
            .expect("token");
        assert_eq!(recalled_again.id, first.id);
        assert_eq!(
            skip(&db_path, &doctor, first.id).err().map(|e| e.code()),
            Some("FORBIDDEN")
        );
        let done = mark_done(&db_path, &doctor, first.id).expect("done");
        assert_eq!(done.status, TokenStatus::Done);

        let shift = shift_service::active(&db_path)
            .expect("shift")
            .expect("active");
        let patient = patient_service::create_or_find(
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
        .expect("patient");
        let second_visit = visit_service::create(
            &db_path,
            crate::models::visit::CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: Some(doctor_id),
                notes: None,
            },
        )
        .expect("visit");
        visit_service::add_charge(
            &db_path,
            crate::models::visit::CreateVisitCharge {
                visit_id: second_visit.id,
                category: "doctor_fee".into(),
                description: "Consultation fee".into(),
                amount_paise: 50_000,
                paid_method: None,
                paid_reference: None,
            },
            "reception",
        )
        .expect("charge");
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
        let skipped = skip(&db_path, &reception, second.id).expect("skip");
        assert_eq!(skipped.status, TokenStatus::Skipped);
        let restored = unskip(&db_path, &reception, second.id).expect("unskip");
        assert_eq!(restored.status, TokenStatus::Waiting);
        let cancelled = cancel(
            &db_path,
            &reception,
            CancelTokenInput {
                id: second.id,
                reason: "Patient left".into(),
            },
        )
        .expect("cancel");
        assert_eq!(cancelled.status, TokenStatus::Cancelled);
        assert_eq!(
            visit_service::get(&db_path, second_visit.id)
                .expect("visit")
                .visit
                .status,
            "cancelled"
        );
        let groups = grouped(&db_path, &reception, "2026-11-27").expect("groups");
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].doctor_id, doctor_id);
        assert_eq!(groups[0].recently_done.len(), 1);
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn cancelling_an_invoiced_visit_is_refused_without_mutating_money_rows() {
        let db_path = path();
        let (doctor_id, visit_id) = seed(&db_path);
        let reception = actor(Role::Reception, None);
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
        let charge = visit_service::add_charge(
            &db_path,
            crate::models::visit::CreateVisitCharge {
                visit_id,
                category: "doctor_fee".into(),
                description: "Consultation fee".into(),
                amount_paise: 50_000,
                paid_method: Some("cash".into()),
                paid_reference: None,
            },
            "reception",
        )
        .expect("paid charge");
        // A waiting token blocks invoicing (VISIT_IN_QUEUE); a skipped one
        // can still be cancelled, which is the path this test guards.
        skip(&db_path, &reception, token.id).expect("skip");
        let invoiced = visit_service::set_status(
            &db_path,
            visit_id,
            crate::models::visit::SetVisitStatus {
                status: "completed".into(),
            },
            Some("cashier"),
        )
        .expect("invoice");
        // Back to waiting, as rows invoiced before the guard can be.
        token_repo::set_status(
            &db::open(&db_path).expect("open"),
            token.id,
            TokenStatus::Skipped,
            TokenStatus::Waiting,
        )
        .expect("unskip");

        let error = cancel(
            &db_path,
            &reception,
            CancelTokenInput {
                id: token.id,
                reason: "Patient changed their mind".into(),
            },
        )
        .expect_err("an invoiced visit cannot be cancelled");
        assert_eq!(error.code(), "INVOICE_ALREADY_ISSUED");

        let connection = db::open(&db_path).expect("open");
        let token_status: String = connection
            .query_row(
                "SELECT status FROM visit_tokens WHERE id = ?1",
                [token.id],
                |row| row.get(0),
            )
            .expect("token status");
        assert_eq!(token_status, "waiting");
        let (status, invoice): (String, Option<String>) = connection
            .query_row(
                "SELECT status, invoice_number FROM visits WHERE id = ?1",
                [visit_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("visit");
        assert_eq!(status, "completed");
        assert_eq!(invoice, invoiced.invoice_number);
        let voided: i64 = connection
            .query_row(
                "SELECT voided_at IS NOT NULL FROM visit_charges WHERE id = ?1",
                [charge.id],
                |row| row.get(0),
            )
            .expect("charge state");
        assert_eq!(voided, 0);
        drop(connection);
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn cancelling_on_a_finalized_day_is_refused_without_mutating_the_visit() {
        let db_path = path();
        let (doctor_id, visit_id) = seed(&db_path);
        let reception = actor(Role::Reception, None);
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

        let connection = db::open(&db_path).expect("open");
        let shift_id: i64 = connection
            .query_row(
                "SELECT id FROM shifts WHERE business_date = '2026-11-27'",
                [],
                |row| row.get(0),
            )
            .expect("shift id");
        drop(connection);
        // Close at the repository level so the waiting token remains unchanged.
        let connection = db::open(&db_path).expect("open for close");
        connection
            .execute(
                "UPDATE shifts SET closed_at = datetime('now') WHERE id = ?1",
                [shift_id],
            )
            .expect("close shift");
        drop(connection);
        crate::services::daily_record_service::finalize(
            &db_path,
            "2026-11-27",
            crate::models::daily_record::FinalizeDailyRecord {
                finalized_by: "manager".into(),
                notes: None,
            },
            "admin",
        )
        .expect("finalize day");

        let error = cancel(
            &db_path,
            &reception,
            CancelTokenInput {
                id: token.id,
                reason: "Late cancellation".into(),
            },
        )
        .expect_err("finalized day is frozen");
        assert_eq!(error.code(), "DAY_FINALIZED");

        let connection = db::open(&db_path).expect("open again");
        let status: String = connection
            .query_row(
                "SELECT status FROM visit_tokens WHERE id = ?1",
                [token.id],
                |row| row.get(0),
            )
            .expect("token status");
        assert_eq!(status, "waiting");
        let visit_status: String = connection
            .query_row(
                "SELECT status FROM visits WHERE id = ?1",
                [visit_id],
                |row| row.get(0),
            )
            .expect("visit status");
        assert_eq!(visit_status, "open");
        drop(connection);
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

    #[test]
    fn public_display_honours_the_display_name_setting() {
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
        {
            let connection = db::open(&db_path).expect("open");
            settings_repo::set(&connection, "queue.display_show_full_name", "true")
                .expect("display setting");
        }
        let public = display(
            &db_path,
            QueueQuery {
                business_date: "2026-11-27".into(),
                doctor_id: None,
            },
        )
        .expect("display");
        assert!(public.show_full_name);
        assert_eq!(public.items[0].patient_name, "Ayesha Khan");
        std::fs::remove_file(db_path).ok();
    }
}
