//! No usable QR (broken camera, station off, away from reception)? The staff
//! member asks; an admin approves and the action runs with method
//! `admin_override`, audited. One pending request per person.

use std::net::IpAddr;
use std::path::Path;

use serde_json::json;

use crate::db::{self, repositories::{attendance_override_repo as repo, user_repo}};
use crate::errors::AppError;
use crate::models::notification::NewNotification;
use crate::models::qr_attendance::{AttendanceAction as Action, DecideOverride, ListOverrides, OverrideRequest, RequestOverride};
use crate::models::role::RoleProfile;
use crate::models::user::SessionUser;
use crate::services::events::EventBus;
use crate::services::shift_service::Mark;
use crate::services::{audit_service, notification_worker};

use super::perform::{perform, Perform};
use super::{domain, scan::state_in};

fn label(action: &str) -> &'static str {
    match action {
        "check_in" => "Check in",
        "check_out" => "Check out",
        "pause" => "Pause",
        "resume" => "Resume",
        _ => "Close shift",
    }
}

fn clean(text: Option<&str>) -> Option<String> {
    text.map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
}

pub fn request_override(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    input: RequestOverride,
) -> Result<OverrideRequest, AppError> {
    if actor.role == RoleProfile::Admin {
        return Err(domain("ADMIN_ACTS_DIRECTLY", "Admins record attendance directly; no request is needed."));
    }
    let reason = clean(input.reason.as_deref());
    if reason.as_deref().is_some_and(|text| text.chars().count() > 300) {
        return Err(AppError::Validation("reason must be 300 characters or fewer".into()));
    }
    let connection = db::open(db_path)?;
    let state = state_in(&connection, actor.id)?;
    if !state.choices.contains(&input.action) {
        return Err(domain("ACTION_NOT_AVAILABLE", "That action does not fit your attendance right now."));
    }
    let cash = match input.action {
        Action::ShiftClose => Some(
            input
                .closing_cash_paise
                .filter(|cash| *cash >= 0)
                .ok_or_else(|| AppError::Validation("Enter the cash counted in the drawer".into()))?,
        ),
        _ => None,
    };
    if repo::pending_for_user(&connection, actor.id)?.is_some() {
        return Err(domain("OVERRIDE_ALREADY_PENDING", "You already have a request waiting for an admin."));
    }
    let id = repo::insert(&connection, actor.id, input.action.as_str(), reason.as_deref(), state.shift_id, cash)?;
    let request = repo::find(&connection, id)?.ok_or_else(|| AppError::NotFound("override request".into()))?;
    audit_service::record_in(
        &connection,
        "attendance.override_request",
        "user",
        Some(&actor.id.to_string()),
        &format!("{} asked for an override: {}", actor.username, label(&request.action)),
        Some(&actor.username),
    )?;
    let body = match &reason {
        Some(reason) => format!("{} — {reason}", label(&request.action)),
        None => label(&request.action).to_owned(),
    };
    for admin in user_repo::list(&connection)?.iter().filter(|u| u.active && u.role == RoleProfile::Admin) {
        let note = NewNotification {
            user_id: admin.id,
            sender_user_id: Some(actor.id),
            kind: "attendance_override_request".into(),
            title: format!("{} asks for an attendance override", actor.full_name),
            body: body.clone(),
            payload: json!({ "request_id": id, "action": request.action }),
            scheduled_for: None,
        };
        if let Err(error) = notification_worker::enqueue_and_broadcast(db_path, events, note) {
            eprintln!("attendance override: notifying admin {} failed: {error}", admin.id);
        }
    }
    Ok(request)
}

pub fn list_overrides(db_path: &Path, query: ListOverrides) -> Result<Vec<OverrideRequest>, AppError> {
    repo::list(&db::open(db_path)?, query.pending_only)
}

pub fn cancel_override(db_path: &Path, actor: &SessionUser, id: i64) -> Result<(), AppError> {
    let connection = db::open(db_path)?;
    let request = repo::find(&connection, id)?.ok_or_else(|| AppError::NotFound(format!("override request {id}")))?;
    if request.user_id != actor.id {
        return Err(domain("FORBIDDEN", "You can only cancel your own request"));
    }
    if !repo::decide(&connection, id, "cancelled", actor.id, None)? {
        return Err(domain("OVERRIDE_DECIDED", "This request was already decided."));
    }
    Ok(())
}

/// Admin only (checked by the command). Approval runs the action for the
/// requester in the same transaction as the decision.
pub fn decide_override(
    db_path: &Path,
    events: &EventBus,
    admin: &SessionUser,
    input: DecideOverride,
    client_ip: IpAddr,
) -> Result<OverrideRequest, AppError> {
    let note = clean(input.note.as_deref());
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let request = repo::find(&transaction, input.id)?
        .ok_or_else(|| AppError::NotFound(format!("override request {}", input.id)))?;
    if request.status != "pending" {
        return Err(domain("OVERRIDE_DECIDED", "This request was already decided."));
    }
    let action = Action::parse(&request.action)
        .ok_or_else(|| AppError::InvariantViolated(format!("override action {}", request.action)))?;
    if input.approve {
        let job = Perform {
            actor: admin,
            mark: Mark::with_method("admin_override"),
            ip: client_ip,
            closing_cash_paise: request.closing_cash_paise,
            notes: request.reason.clone().or_else(|| note.clone()),
            pause_reason: None,
        };
        perform(&transaction, request.user_id, action, &job)?;
    }
    let status = if input.approve { "approved" } else { "rejected" };
    if !repo::decide(&transaction, request.id, status, admin.id, note.as_deref())? {
        return Err(domain("OVERRIDE_DECIDED", "This request was already decided."));
    }
    audit_service::record_in(
        &transaction,
        "attendance.override",
        "user",
        Some(&request.user_id.to_string()),
        &format!("{status} override for {}: {}{}", request.username, label(&request.action),
            note.as_deref().map(|n| format!(" ({n})")).unwrap_or_default()),
        Some(&admin.username),
    )?;
    let decided = repo::find(&transaction, request.id)?.ok_or_else(|| AppError::NotFound("override request".into()))?;
    transaction.commit()?;
    let notice = NewNotification {
        user_id: request.user_id,
        sender_user_id: Some(admin.id),
        kind: "attendance_override_decided".into(),
        title: format!("{} {status}", label(&request.action)),
        body: note.unwrap_or_else(|| format!("Your request was {status} by {}", admin.full_name)),
        payload: json!({ "request_id": request.id, "status": status }),
        scheduled_for: None,
    };
    if let Err(error) = notification_worker::enqueue_and_broadcast(db_path, events, notice) {
        eprintln!("attendance override: notifying user {} failed: {error}", request.user_id);
    }
    Ok(decided)
}
