//! One shift-state predicate for everyone, and the sign-out pause.
//!
//! `state_of` is the only place an open shift becomes active / paused /
//! orphaned. `context_for` (the SPA gate) and `open_at` (which refuses a
//! second shift) both use it, so the gate can never offer "Open a shift" for
//! a user the server would refuse.
//!
//! Signing out pauses the shift (`pause_on_sign_out`) once the user is signed
//! in nowhere else; the worker does the same for sessions that simply expired
//! (`pause_signed_out_shifts`). The next sign-in then sees "paused — resume or
//! close", never a dangling running session.

use std::path::Path;

use chrono::Utc;
use rusqlite::Connection;
use serde_json::json;

use crate::db::{self, repositories::{shift_repo, shift_session_repo}};
use crate::errors::AppError;
use crate::models::shift::Shift;
use crate::models::user::SessionUser;
use crate::services::audit_service;

pub const LOGGED_OUT: &str = "logged_out";
pub const SESSION_EXPIRED: &str = "session_expired";

/// closed | paused | active | orphaned. Orphaned = open, not paused, and no
/// running session: nobody can work in it until it is resumed or closed.
pub fn state_of(connection: &Connection, shift: &Shift) -> Result<&'static str, AppError> {
    if shift.closed_at.is_some() {
        return Ok("closed");
    }
    if shift.paused_at.is_some() {
        return Ok("paused");
    }
    Ok(match shift_session_repo::running_for_shift(connection, shift.id)? {
        Some(_) => "active",
        None => "orphaned",
    })
}

/// `SHIFT_ALREADY_OPEN` with what the client needs to show the right dialog.
pub(super) fn already_open(connection: &Connection, shift: &Shift) -> Result<AppError, AppError> {
    let state = state_of(connection, shift)?;
    let message = match state {
        "paused" => "Your shift is paused. Resume or close it before opening another",
        "orphaned" => "Your previous shift was not closed properly. Resume or close it",
        _ => "You already have a shift open. Resume or close it before opening another",
    };
    Ok(AppError::with_data(
        "SHIFT_ALREADY_OPEN",
        message,
        json!({
            "existing_shift_id": shift.id,
            "state": state,
            "opened_at": shift.opened_at,
            "business_date": shift.business_date,
            "can_resume": state != "active",
            "can_close": true,
        }),
    ))
}

fn now_utc() -> String {
    Utc::now().naive_utc().format("%Y-%m-%d %H:%M:%S").to_string()
}

/// Called after a sign-out revoked its token. Pauses the user's running shift
/// unless they are still signed in on another device (a phone sign-out must
/// not pause the desk). Returns the paused shift id.
pub fn pause_on_sign_out(db_path: &Path, user_id: i64, actor: &str) -> Result<Option<i64>, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    if shift_repo::live_login_count(&transaction, user_id, &now_utc())? > 0 {
        return Ok(None);
    }
    let Some(shift) = shift_repo::open_for_user(&transaction, user_id)? else {
        return Ok(None);
    };
    if shift.paused_at.is_some() {
        return Ok(None);
    }
    pause_in(&transaction, &shift, LOGGED_OUT, actor)?;
    transaction.commit()?;
    Ok(Some(shift.id))
}

/// Logout's entry point. A sign-out never fails because of its shift: an
/// error here is logged and the worker's sweep pauses the shift later.
pub fn pause_after_logout(db_path: &Path, user: &SessionUser) {
    match pause_on_sign_out(db_path, user.id, &user.username) {
        Ok(Some(id)) => eprintln!("logout: paused shift {id} of {}", user.username),
        Ok(None) => {}
        Err(error) => eprintln!("logout: pausing the shift of {} failed: {error}", user.username),
    }
}

/// Worker sweep: running shifts whose owner is signed in nowhere (session
/// expired or revoked) are paused as `session_expired`. Never closes anything.
pub fn pause_signed_out_shifts(db_path: &Path) -> Result<Vec<i64>, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let ids = shift_repo::running_without_login(&transaction, &now_utc())?;
    for id in &ids {
        if let Some(shift) = shift_repo::find_by_id(&transaction, *id)? {
            pause_in(&transaction, &shift, SESSION_EXPIRED, "system")?;
        }
    }
    transaction.commit()?;
    Ok(ids)
}

/// Ends the running session (`paused`, note says why) and marks the shift
/// paused. `paused_by` stays empty: nobody paused it on the owner's behalf.
fn pause_in(connection: &Connection, shift: &Shift, reason: &str, actor: &str) -> Result<(), AppError> {
    let label = if reason == LOGGED_OUT { "signed out" } else { "session expired" };
    if let Some(session) = shift_session_repo::running_for_shift(connection, shift.id)? {
        shift_session_repo::end(connection, session.id, "paused", None)?;
        shift_repo::set_session_note(connection, session.id, &format!("Paused: {label}"))?;
    }
    shift_repo::set_paused(connection, shift.id, Some(reason), None)?;
    audit_service::record_in(
        connection,
        "shift.pause",
        "shift",
        Some(&shift.id.to_string()),
        &format!(
            "Paused {} shift of {} ({label})",
            shift.shift_type,
            shift.opened_by.as_deref().unwrap_or("unknown")
        ),
        Some(actor),
    )
}
