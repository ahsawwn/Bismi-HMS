//! The recovery dialog's two actions on a paused or orphaned shift: resume it
//! (a new session, never a second running one) or close it (cash count with
//! the owner's OTP, or an admin closing without a count). Both are audited as
//! `shift.recovered` with the state they started from, and tell the admins.

use std::net::IpAddr;
use std::path::Path;

use serde_json::json;

use crate::db::{self, repositories::{shift_repo, shift_session_repo, user_repo}};
use crate::errors::AppError;
use crate::models::notification::NewNotification;
use crate::models::role::RoleProfile;
use crate::models::shift::{CloseOrphanedShift, CloseShift, ForceShiftAction, Shift};
use crate::models::user::{Role, SessionUser};
use crate::services::{audit_service, events::EventBus, notification_worker};

use super::{domain, require_shift, state_of};

/// Owner or admin, and only a shift nobody is working in.
fn recoverable(connection: &rusqlite::Connection, shift_id: i64, actor: &SessionUser) -> Result<(Shift, &'static str), AppError> {
    let shift = require_shift(connection, shift_id)?;
    if shift.user_id != Some(actor.id) && actor.role != RoleProfile::Admin {
        return Err(domain("FORBIDDEN", "Only the shift's owner or an admin can recover it"));
    }
    let state = state_of(connection, &shift)?;
    if state == "active" {
        return Err(domain("SHIFT_ACTIVE", "This shift is running normally; nothing to recover"));
    }
    Ok((shift, state))
}

pub fn resume_orphaned_shift(db_path: &Path, events: &EventBus, shift_id: i64, actor: &SessionUser) -> Result<Shift, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let (shift, state) = recoverable(&transaction, shift_id, actor)?;
    let owner = shift
        .user_id
        .ok_or_else(|| domain("SHIFT_HAS_NO_OWNER", "This shift has no owner to resume it for"))?;
    if shift_session_repo::running_for_user(&transaction, owner)?.is_some() {
        return Err(domain("SESSION_ALREADY_RUNNING", "That user is already working in a session"));
    }
    let session = shift_session_repo::start(&transaction, shift.id, owner, None)?;
    shift_session_repo::link_attendance(&transaction, owner, session.id)?;
    shift_repo::set_paused(&transaction, shift.id, None, None)?;
    let summary = format!("Resumed {} shift of {} (was {state})", shift.shift_type, owner_name(&shift));
    audit_service::record_in(&transaction, "shift.recovered", "shift", Some(&shift.id.to_string()), &summary, Some(&actor.username))?;
    let resumed = shift_repo::find_by_id(&transaction, shift.id)?
        .ok_or_else(|| AppError::NotFound("resumed shift".into()))?;
    transaction.commit()?;
    notify_admins(db_path, events, actor, &resumed, "resumed", state, &summary);
    Ok(resumed)
}

pub fn close_orphaned_shift(
    db_path: &Path,
    events: &EventBus,
    input: CloseOrphanedShift,
    actor: &SessionUser,
    client_ip: IpAddr,
) -> Result<Shift, AppError> {
    let state = {
        let connection = db::open(db_path)?;
        recoverable(&connection, input.shift_id, actor)?.1
    };
    let notes = input.notes.as_deref().map(str::trim).filter(|n| !n.is_empty()).map(str::to_owned);
    let closed = match input.closing_cash_paise {
        Some(cash) => super::close_notifying(
            db_path,
            Some(events),
            CloseShift {
                shift_id: input.shift_id,
                actual_cash_paise: cash,
                notes: notes.clone(),
                otp_code: input.otp_code,
                qr_code: input.qr_code,
            },
            actor,
            client_ip,
        )?,
        None if input.admin_override && actor.role == RoleProfile::Admin => super::force_close_shift(
            db_path,
            ForceShiftAction { shift_id: input.shift_id, admin_reason: notes.clone().unwrap_or_default() },
            actor,
        )?,
        None => return Err(AppError::Validation("Count the cash in the drawer to close this shift".into())),
    };
    let how = if input.closing_cash_paise.is_some() { "with cash count" } else { "without cash count" };
    let summary = format!("Closed {} shift of {} {how} (was {state})", closed.shift_type, owner_name(&closed));
    audit_service::record(db_path, "shift.recovered", "shift", Some(&closed.id.to_string()), &summary, Some(&actor.username))?;
    notify_admins(db_path, events, actor, &closed, "closed", state, &summary);
    Ok(closed)
}

fn owner_name(shift: &Shift) -> &str {
    shift.opened_by.as_deref().unwrap_or("unknown")
}

/// After commit; a failed notification is only logged (the recovery stands).
fn notify_admins(db_path: &Path, events: &EventBus, actor: &SessionUser, shift: &Shift, action: &str, state: &str, body: &str) {
    let admins = match db::open(db_path).and_then(|c| user_repo::list(&c)) {
        Ok(users) => users,
        Err(error) => return eprintln!("shift recovery: listing admins failed: {error}"),
    };
    for admin in admins.iter().filter(|u| u.active && u.role == Role::Admin && u.id != actor.id) {
        let input = NewNotification {
            user_id: admin.id,
            sender_user_id: Some(actor.id),
            kind: "shift_recovered".into(),
            title: format!("Shift recovered by {}", actor.full_name),
            body: body.into(),
            payload: json!({ "shift_id": shift.id, "action": action, "previous_state": state }),
            scheduled_for: None,
        };
        if let Err(error) = notification_worker::enqueue_and_broadcast(db_path, events, input) {
            eprintln!("shift recovery: notifying admin {} failed: {error}", admin.id);
        }
    }
}
