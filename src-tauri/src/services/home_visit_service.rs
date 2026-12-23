//! Reception's "Schedule Home Visit" dialog — a dedicated path to a
//! `visit_type = 'home_visit'` row (`reception_service::HOME_VISIT`),
//! separate from the `NewVisitDialog` toggle (which still exists, doctor
//! mandatory, for a doctor going out right now). Here doctor and nurse are
//! each optional; at least one is required, and neither gets a queue token —
//! a home visit is not worked from the walk-in queue. Doctor and/or nurse
//! are told via a task (`task_service::create_task`), which already
//! notifies them; this never duplicates that notification.

use std::path::Path;

use rusqlite::TransactionBehavior;

use crate::db::{self, repositories::{doctor_repo, ipd_repo, nurse_duty_repo, patient_search_repo}};
use crate::errors::AppError;
use crate::models::home_visit::{ScheduleHomeVisit, ScheduleHomeVisitResult};
use crate::models::task::CreateTaskInput;
use crate::models::user::{Role, SessionUser};
use crate::models::visit::{CreateVisit, CreateVisitCharge};
use crate::services::{
    audit_service, events::EventBus, patient_service, permission_service, reception_service,
    shift_service, task_service, visit_service,
};

const MAX_ADDRESS: usize = 500;
/// A doctor task not acted on by 4 hours after the visit expires; a nurse
/// task the same. Clamped to the task system's own 1-minute..7-day window.
const TASK_BUFFER_MINUTES: i64 = 4 * 60;

pub fn schedule(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    input: ScheduleHomeVisit,
) -> Result<ScheduleHomeVisitResult, AppError> {
    if !matches!(actor.role, Role::Admin | Role::Reception) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Your role cannot schedule home visits".into(),
        });
    }
    if input.doctor_id.is_none() && input.nurse_staff_id.is_none() {
        return Err(AppError::Validation(
            "Assign at least one of doctor or nurse".into(),
        ));
    }
    let address = input.address.trim();
    if address.is_empty() || address.chars().count() > MAX_ADDRESS {
        return Err(AppError::Validation(format!(
            "Address is required (at most {MAX_ADDRESS} characters)"
        )));
    }
    if input.scheduled_at.trim().is_empty() {
        return Err(AppError::Validation("Scheduled date and time are required".into()));
    }
    if input.charge_paise < 0 {
        return Err(AppError::Validation("Charge cannot be negative".into()));
    }
    if input.new_patient.is_some() {
        permission_service::require(db_path, actor, "edit_patients")?;
    }

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let shift = shift_service::require_active_shift_named(&transaction, &actor.username)?;

    let doctor_name = if let Some(doctor_id) = input.doctor_id {
        let doctor = doctor_repo::find_by_id(&transaction, doctor_id)?
            .ok_or_else(|| AppError::NotFound(format!("doctor {doctor_id}")))?;
        if !doctor.active {
            return Err(AppError::Validation("doctor is not active".into()));
        }
        if !doctor.home_visit_enabled {
            return Err(AppError::Domain {
                code: "HOME_VISIT_DISABLED",
                message: format!("{} does not take home visits (Settings → Doctors)", doctor.name),
            });
        }
        Some(doctor.name)
    } else {
        None
    };
    if let Some(nurse_staff_id) = input.nurse_staff_id {
        if !nurse_duty_repo::active_nurse_staff_exists(&transaction, nurse_staff_id)? {
            return Err(AppError::Domain {
                code: "NURSE_NOT_FOUND",
                message: "That nurse was not found or is not active".into(),
            });
        }
    }

    let patient_id = match (input.patient_id, input.new_patient) {
        (Some(id), None) => id,
        (None, Some(new)) => patient_service::register_in(&transaction, actor, new)?.id,
        _ => {
            return Err(AppError::Validation(
                "choose an existing patient or enter a new one".into(),
            ))
        }
    };

    let visit = visit_service::create_in(
        &transaction,
        &CreateVisit {
            shift_id: shift.id,
            patient_id,
            doctor_id: input.doctor_id,
            notes: input.notes.clone(),
        },
    )?;
    ipd_repo::set_visit_type(&transaction, visit.id, reception_service::HOME_VISIT)?;
    nurse_duty_repo::set_home_visit_schedule(
        &transaction,
        visit.id,
        address,
        input.scheduled_at.trim(),
        input.nurse_staff_id,
        input.charge_paise,
    )?;
    if input.charge_paise > 0 {
        visit_service::add_charge_in(
            &transaction,
            CreateVisitCharge {
                visit_id: visit.id,
                category: if input.doctor_id.is_some() { "doctor_fee".into() } else { "other".into() },
                description: "Home visit".into(),
                amount_paise: input.charge_paise,
                paid_method: None,
                paid_reference: None,
            },
            &actor.username,
        )?;
    }
    audit_service::record_in(
        &transaction,
        "home_visit.schedule",
        "visit",
        Some(&visit.id.to_string()),
        &format!(
            "Scheduled a home visit for {} at {}",
            visit.patient_name, input.scheduled_at
        ),
        Some(&actor.username),
    )?;
    patient_search_repo::record_view(&transaction, actor.id, patient_id)?;
    transaction.commit()?;

    let when = input.scheduled_at.trim();
    let title = format!("Home visit · {} · {}", visit.patient_name, when);
    let doctor_task_id = match input.doctor_id {
        Some(doctor_id) => {
            notify_assigned(db_path, events, actor, doctor_repo_user_id(db_path, doctor_id)?, &title, visit.id)?
        }
        None => None,
    };
    let nurse_task_id = match input.nurse_staff_id {
        Some(staff_id) => {
            notify_assigned(db_path, events, actor, nurse_user_id(db_path, staff_id)?, &title, visit.id)?
        }
        None => None,
    };

    let _ = doctor_name; // kept for a future slip/print; not needed for the task text today.
    Ok(ScheduleHomeVisitResult {
        visit_id: visit.id,
        patient_name: visit.patient_name,
        doctor_task_id,
        nurse_task_id,
    })
}

fn doctor_repo_user_id(db_path: &Path, doctor_id: i64) -> Result<Option<i64>, AppError> {
    nurse_duty_repo::user_id_for_doctor(&db::open(db_path)?, doctor_id)
}

fn nurse_user_id(db_path: &Path, staff_id: i64) -> Result<Option<i64>, AppError> {
    nurse_duty_repo::user_id_for_nurse_staff(&db::open(db_path)?, staff_id)
}

/// A task is the existing, already-wired notification path
/// (`task_service::create_task` calls `enqueue_and_broadcast` after commit);
/// a staff member with no active login (rare) simply gets no task — the
/// visit itself still exists and is visible on the desk.
fn notify_assigned(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    user_id: Option<i64>,
    title: &str,
    visit_id: i64,
) -> Result<Option<i64>, AppError> {
    let Some(target_user_id) = user_id else { return Ok(None) };
    let task = task_service::create_task(
        db_path,
        events,
        actor,
        CreateTaskInput {
            title: title.to_string(),
            description: None,
            priority: "normal".into(),
            target_type: "user".into(),
            target_user_id: Some(target_user_id),
            target_role: None,
            target_group_id: None,
            target_visit_id: Some(visit_id),
            target_bed_id: None,
            expires_in_minutes: Some(TASK_BUFFER_MINUTES),
        },
    )?;
    Ok(Some(task.id))
}

#[cfg(test)]
mod tests;
