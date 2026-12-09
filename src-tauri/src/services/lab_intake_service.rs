//! Lab-led walk-in flow: patient, visit, tests and a reception billing handoff.
//! No prices or invoice numbers ever cross this boundary.

use std::path::Path;

use rusqlite::TransactionBehavior;

use crate::db::{
    self,
    repositories::{ipd_repo, print_request_repo, shift_repo, walkin_lab_repo},
};
use crate::errors::AppError;
use crate::models::lab::CreateLabOrder;
use crate::models::lab_intake::{LabIntakeResult, NewLabIntake};
use crate::models::user::{Role, SessionUser};
use crate::models::visit::CreateVisit;
use crate::services::events::EventBus;
use crate::services::{
    audit_service, lab_notifications, lab_service, patient_service, visit_service,
    walkin_lab_service,
};

const HANDOFF_NOTE: &str = "Lab intake — send to reception for invoice";

pub fn create(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    input: NewLabIntake,
) -> Result<LabIntakeResult, AppError> {
    if !matches!(actor.role, Role::Admin | Role::Lab) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Your role cannot register lab patients".into(),
        });
    }
    if input.test_ids.is_empty() && input.profile_ids.is_empty() {
        return Err(AppError::Validation("select at least one lab test".into()));
    }

    let mut connection = db::open(db_path)?;
    let shift = shift_repo::any_open(&connection)?.ok_or_else(|| AppError::Domain {
        code: "SHIFT_CLOSED",
        message: "Open a shift before registering a lab patient".into(),
    })?;

    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let patient = patient_service::register_for_lab(
        &transaction,
        actor,
        input.patient,
        input.existing_patient_id,
        input.allow_shared_phone,
    )?;
    let visit = visit_service::create_in(
        &transaction,
        &CreateVisit {
            shift_id: shift.id,
            patient_id: patient.id,
            doctor_id: None,
            notes: Some(HANDOFF_NOTE.into()),
        },
    )?;
    let order = lab_service::create_order_in(
        &transaction,
        CreateLabOrder {
            visit_id: visit.id,
            test_ids: input.test_ids,
            profile_ids: input.profile_ids,
            notes: input.notes,
        },
    )?;
    // A lab-counter walk-in: no doctor, no token. Reception collects through the
    // handoff and prints the walk-in receipt; results are timed from registration.
    ipd_repo::set_visit_type(&transaction, visit.id, walkin_lab_service::VISIT_TYPE)?;
    let now = chrono::Local::now().naive_local();
    let due = walkin_lab_service::compute_reporting_time(&transaction, visit.id, now)?;
    let reporting_at = due.format(walkin_lab_service::turnaround::LOCAL_FORMAT).to_string();
    walkin_lab_repo::set_report_due(&transaction, visit.id, &reporting_at)?;
    let handoff_id = print_request_repo::insert(
        &transaction,
        visit.id,
        Some(order.id),
        "billing_handoff",
        &actor.username,
        "approved",
    )?;
    audit_service::record_in(
        &transaction,
        "lab_intake.created",
        "visit",
        Some(&visit.id.to_string()),
        &format!("Sent {} to reception for billing", patient.name),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    lab_notifications::order_created(db_path, events, &order, actor);

    Ok(LabIntakeResult {
        patient_id: patient.id,
        visit_id: visit.id,
        lab_order_id: order.id,
        handoff_id,
        reporting_time: walkin_lab_service::format_reporting_time(due, now),
        reporting_at,
    })
}

#[cfg(test)]
mod tests;
