//! Cross-match requests: raised by a doctor or the desk, cancelled with a
//! reason. A request's status is re-derived from its units after every change.

use std::path::Path;

use rusqlite::Connection;
use serde_json::json;

use super::{clean, compat, domain, ensure_enabled, scope};
use crate::db::{
    self,
    repositories::{blood_request_repo, blood_unit_repo, cross_match_repo, user_repo},
};
use crate::errors::AppError;
use crate::models::bloodbank::{AdmissionBlood, BloodRequest, CreateRequestInput, CrossMatch, VisitBlood};
use crate::models::notification::NewNotification;
use crate::models::user::{Role, SessionUser};
use crate::services::events::EventBus;
use crate::services::notification_worker::enqueue_and_broadcast;
use crate::services::{audit_service, doctor_scope, nursing_service};

pub const REQUEST_KIND: &str = "blood_request";
const URGENCIES: [&str; 3] = ["routine", "urgent", "emergency"];
const MAX_UNITS: i64 = 10;

pub(super) fn find(connection: &Connection, request_id: i64) -> Result<BloodRequest, AppError> {
    blood_request_repo::find(connection, request_id)?
        .ok_or_else(|| AppError::NotFound(format!("blood request {request_id}")))
}

pub(super) fn ensure_open(request: &BloodRequest) -> Result<(), AppError> {
    if matches!(request.status.as_str(), "cancelled" | "rejected" | "transfused") {
        Err(domain("REQUEST_CLOSED", format!("This request is {}", request.status)))
    } else {
        Ok(())
    }
}

/// pending → matched → issued → partially_transfused → transfused, from the
/// standing cross-matches. Cancelled and rejected requests never change.
pub(super) fn refresh_status(connection: &Connection, request_id: i64) -> Result<String, AppError> {
    let request = find(connection, request_id)?;
    if matches!(request.status.as_str(), "cancelled" | "rejected") {
        return Ok(request.status);
    }
    let wanted = request.units_requested;
    let status = if request.transfused_count >= wanted {
        "transfused"
    } else if request.transfused_count > 0 {
        "partially_transfused"
    } else if request.issued_count > 0 {
        "issued"
    } else if request.matched_count >= wanted {
        "matched"
    } else {
        "pending"
    };
    if status != request.status {
        blood_request_repo::set_status(connection, request_id, status)?;
    }
    Ok(status.into())
}

pub fn create_request(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    input: CreateRequestInput,
) -> Result<BloodRequest, AppError> {
    compat::ensure_component(&input.component)?;
    if !(1..=MAX_UNITS).contains(&input.units_requested) {
        return Err(AppError::Validation(format!("Request 1-{MAX_UNITS} units")));
    }
    let urgency = input.urgency.as_deref().unwrap_or("routine");
    if !URGENCIES.contains(&urgency) {
        return Err(AppError::Validation("Urgency must be routine, urgent or emergency".into()));
    }
    let mut connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    let (patient_id, _, visit_status) = blood_request_repo::visit_patient(&connection, input.visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {}", input.visit_id)))?;
    scope::ensure_visit_write(&connection, actor, input.visit_id)?;
    if visit_status == "cancelled" {
        return Err(domain("VISIT_CANCELLED", "This visit was cancelled"));
    }
    if patient_id.is_none() {
        return Err(domain("PATIENT_REQUIRED", "Link this visit to a registered patient first"));
    }
    let transaction = connection.transaction()?;
    let id = blood_request_repo::insert(&transaction, &input, urgency, actor.id)?;
    audit_service::record_in(
        &transaction,
        "bloodbank.request.create",
        "blood_request",
        Some(&id.to_string()),
        &format!(
            "{} unit(s) {} requested ({urgency}) for visit {}",
            input.units_requested,
            compat::component_label(&input.component),
            input.visit_id
        ),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    let request = find(&connection, id)?;
    if let Err(error) = notify_lab(db_path, events, actor, &request) {
        eprintln!("blood request notification failed: {error}");
    }
    Ok(request)
}

/// Lab users hear about every new request; failures never undo the request.
fn notify_lab(db_path: &Path, events: &EventBus, actor: &SessionUser, request: &BloodRequest) -> Result<(), AppError> {
    let users = user_repo::list(&db::open(db_path)?)?;
    let prefix = if request.urgency == "routine" { String::new() } else { format!("{}: ", request.urgency.to_uppercase()) };
    for user in users.iter().filter(|user| user.active && user.role == Role::Lab && user.id != actor.id) {
        enqueue_and_broadcast(
            db_path,
            events,
            NewNotification {
                user_id: user.id,
                sender_user_id: Some(actor.id),
                kind: REQUEST_KIND.into(),
                title: format!("{prefix}Blood request — {}", request.patient_name),
                body: format!(
                    "{} unit(s) {} · {}",
                    request.units_requested,
                    compat::component_label(&request.component),
                    request.indication.as_deref().unwrap_or("no indication given")
                ),
                payload: json!({ "requestId": request.id, "visitId": request.visit_id, "urgency": request.urgency }),
                scheduled_for: None,
            },
        )?;
    }
    Ok(())
}

pub fn list_requests(db_path: &Path, status: Option<&str>) -> Result<Vec<BloodRequest>, AppError> {
    blood_request_repo::list(&db::open(db_path)?, status.filter(|value| !value.is_empty()))
}

pub fn request_cross_matches(db_path: &Path, request_id: i64) -> Result<Vec<CrossMatch>, AppError> {
    cross_match_repo::for_request(&db::open(db_path)?, request_id)
}

/// Cross-matched units go back to stock. Issued units never do: they left the
/// blood bank fridge, so they are discarded.
pub fn cancel_request(
    db_path: &Path,
    actor: &SessionUser,
    request_id: i64,
    reason: &str,
) -> Result<BloodRequest, AppError> {
    let reason = reason.trim();
    if reason.is_empty() || reason.chars().count() > 500 {
        return Err(AppError::Validation("A reason (up to 500 characters) is required".into()));
    }
    let mut connection = db::open(db_path)?;
    let request = find(&connection, request_id)?;
    scope::ensure_visit_write(&connection, actor, request.visit_id)?;
    ensure_open(&request)?;
    if request.transfused_count > 0 {
        return Err(domain("REQUEST_IN_USE", "A transfusion has started on this request; it can no longer be cancelled"));
    }
    let transaction = connection.transaction()?;
    for cross_match in cross_match_repo::for_request(&transaction, request_id)? {
        if cross_match.released_at.is_some() {
            continue;
        }
        cross_match_repo::release(&transaction, cross_match.id)?;
        match cross_match.unit_status.as_str() {
            "crossmatched" => {
                blood_unit_repo::set_status(&transaction, cross_match.blood_unit_id, "crossmatched", "available", Some(actor.id), Some("request cancelled"))?;
            }
            "issued" => {
                blood_unit_repo::set_status(&transaction, cross_match.blood_unit_id, "issued", "discarded", Some(actor.id), Some("issued, request cancelled"))?;
            }
            _ => {}
        }
    }
    blood_request_repo::close(&transaction, request_id, "cancelled", actor.id, reason)?;
    audit_service::record_in(
        &transaction,
        "bloodbank.request.cancel",
        "blood_request",
        Some(&request_id.to_string()),
        &format!("Blood request {request_id} cancelled: {reason}"),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    find(&connection, request_id)
}

pub fn visit_blood(db_path: &Path, actor: &SessionUser, visit_id: i64) -> Result<VisitBlood, AppError> {
    let connection = db::open(db_path)?;
    scope::ensure_visit_read(&connection, actor, visit_id)?;
    Ok(VisitBlood {
        requests: blood_request_repo::for_visit(&connection, visit_id)?,
        cross_matches: cross_match_repo::for_visit(&connection, visit_id)?,
        transfusions: cross_match_repo::transfusions_for_visit(&connection, visit_id)?,
    })
}

/// Every request of a patient, with their cross-matches and transfusions.
pub fn patient_blood(db_path: &Path, actor: &SessionUser, patient_id: i64) -> Result<VisitBlood, AppError> {
    let connection = db::open(db_path)?;
    doctor_scope::ensure_patient_read(&connection, actor, patient_id)?;
    let requests = blood_request_repo::for_patient(&connection, patient_id)?;
    let mut visits: Vec<i64> = requests.iter().map(|request| request.visit_id).collect();
    visits.dedup();
    let (mut cross_matches, mut transfusions) = (Vec::new(), Vec::new());
    for visit_id in visits {
        cross_matches.extend(cross_match_repo::for_visit(&connection, visit_id)?);
        transfusions.extend(cross_match_repo::transfusions_for_visit(&connection, visit_id)?);
    }
    Ok(VisitBlood { requests, cross_matches, transfusions })
}

/// The ward nurse's Blood tab for one admission.
pub fn admission_blood(db_path: &Path, actor: &SessionUser, admission_id: i64) -> Result<AdmissionBlood, AppError> {
    let connection = db::open(db_path)?;
    nursing_service::ensure_admission(&connection, actor, admission_id)?;
    let visit_id = cross_match_repo::admission_visit(&connection, admission_id)?
        .ok_or_else(|| AppError::NotFound(format!("admission {admission_id}")))?;
    let Some(visit_id) = visit_id else {
        return Ok(AdmissionBlood { visit_id: None, patient_blood_group: None, ready: Vec::new(), transfusions: Vec::new() });
    };
    let group = blood_request_repo::visit_patient(&connection, visit_id)?.and_then(|(_, group, _)| group);
    Ok(AdmissionBlood {
        visit_id: Some(visit_id),
        patient_blood_group: clean(group.as_deref()),
        ready: cross_match_repo::ready_for_visit(&connection, visit_id)?,
        transfusions: cross_match_repo::transfusions_for_visit(&connection, visit_id)?,
    })
}
