//! Pause and resume. Neither needs an OTP. The owner pauses or resumes their
//! own shift; an admin may do either to anyone's shift (emergencies).

use std::path::Path;

use crate::db::{self, repositories::{shift_repo, shift_session_repo}};
use crate::errors::AppError;
use crate::models::role::RoleProfile;
use crate::models::shift::{PauseShift, ResumeShift, Shift};
use crate::models::user::SessionUser;
use crate::services::{attendance_service, audit_service};

use super::{domain, require_shift, Mark};

pub const PAUSE_REASONS: [&str; 4] = ["break", "emergency", "leaving-premises", "other"];

/// Owner or admin; returns whether the admin is acting on someone else's shift.
fn authorize(actor: &SessionUser, shift: &Shift) -> Result<bool, AppError> {
    let own = shift.user_id == Some(actor.id);
    if own {
        Ok(false)
    } else if actor.role == RoleProfile::Admin {
        Ok(true)
    } else {
        Err(domain("FORBIDDEN", "Only the shift's owner or an admin can do that"))
    }
}

/// Ends the running session; the shift stays open (paused).
pub fn pause_shift(db_path: &Path, input: PauseShift, actor: &SessionUser) -> Result<Shift, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let shift = pause_in(&transaction, input, actor, Mark::default())?;
    transaction.commit()?;
    Ok(shift)
}

/// Pause inside the caller's transaction (a QR scan spends its token in the
/// same one). Writes the owner's `pause` attendance event.
pub(crate) fn pause_in(
    transaction: &rusqlite::Connection,
    input: PauseShift,
    actor: &SessionUser,
    mark: Mark,
) -> Result<Shift, AppError> {
    let reason = input.reason.trim().to_owned();
    if !PAUSE_REASONS.contains(&reason.as_str()) {
        return Err(AppError::Validation(
            "reason must be break, emergency, leaving-premises or other".into(),
        ));
    }
    let notes = input.notes.as_deref().map(str::trim).filter(|n| !n.is_empty()).map(str::to_owned);
    if reason == "other" && notes.is_none() {
        return Err(AppError::Validation("Say why the shift is paused".into()));
    }
    if notes.as_deref().is_some_and(|n| n.chars().count() > 300) {
        return Err(AppError::Validation("notes must be 300 characters or fewer".into()));
    }

    let shift = require_shift(transaction, input.shift_id)?;
    let forced = authorize(actor, &shift)?;
    if shift.paused_at.is_some() {
        return Err(domain("SHIFT_ALREADY_PAUSED", "This shift is already paused"));
    }
    if let Some(session) = shift_session_repo::running_for_shift(transaction, shift.id)? {
        shift_session_repo::end(transaction, session.id, "paused", None)?;
        if let Some(notes) = &notes {
            transaction.execute(
                "UPDATE shift_sessions SET notes = ?2 WHERE id = ?1",
                rusqlite::params![session.id, notes],
            )?;
        }
    }
    let paused_by = forced.then_some(actor.username.as_str());
    shift_repo::set_paused(transaction, shift.id, Some(&reason), paused_by)?;
    audit_service::record_in(
        transaction,
        if forced { "shift.force_pause" } else { "shift.pause" },
        "shift",
        Some(&shift.id.to_string()),
        &format!(
            "Paused {} shift of {} ({reason}){}",
            shift.shift_type,
            shift.opened_by.as_deref().unwrap_or("unknown"),
            notes.map(|n| format!(": {n}")).unwrap_or_default()
        ),
        Some(&actor.username),
    )?;
    if let Some(owner) = shift.user_id {
        attendance_service::record_event(
            transaction, owner, "pause", mark.method_for(forced), mark.qr_token_id, Some(shift.id), Some(&reason),
        )?;
    }
    shift_repo::find_by_id(transaction, shift.id)?
        .ok_or_else(|| AppError::NotFound("paused shift".into()))
}

/// Starts a new session in the same shift for its owner.
pub fn resume_shift(db_path: &Path, input: ResumeShift, actor: &SessionUser) -> Result<Shift, AppError> {
    resume_with(db_path, input, actor, None)
}

/// `note` (an admin's reason) is appended to the audit entry.
pub(super) fn resume_with(
    db_path: &Path,
    input: ResumeShift,
    actor: &SessionUser,
    note: Option<&str>,
) -> Result<Shift, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let shift = resume_in(&transaction, input, actor, note, Mark::default())?;
    transaction.commit()?;
    Ok(shift)
}

/// Resume inside the caller's transaction; writes the owner's `resume` event.
pub(crate) fn resume_in(
    transaction: &rusqlite::Connection,
    input: ResumeShift,
    actor: &SessionUser,
    note: Option<&str>,
    mark: Mark,
) -> Result<Shift, AppError> {
    let shift = require_shift(transaction, input.shift_id)?;
    let forced = authorize(actor, &shift)?;
    if shift.paused_at.is_none() {
        return Err(domain("SHIFT_NOT_PAUSED", "This shift is not paused"));
    }
    let owner = shift
        .user_id
        .ok_or_else(|| domain("SHIFT_HAS_NO_OWNER", "This shift has no owner to resume it for"))?;
    if shift_session_repo::running_for_user(transaction, owner)?.is_some() {
        return Err(domain("SESSION_ALREADY_RUNNING", "That user is already working in a session"));
    }
    let session = shift_session_repo::start(transaction, shift.id, owner, None)?;
    shift_session_repo::link_attendance(transaction, owner, session.id)?;
    shift_repo::set_paused(transaction, shift.id, None, None)?;
    audit_service::record_in(
        transaction,
        if forced { "shift.force_resume" } else { "shift.resume" },
        "shift",
        Some(&shift.id.to_string()),
        &format!(
            "Resumed {} shift of {} (paused since {}){}",
            shift.shift_type,
            shift.opened_by.as_deref().unwrap_or("unknown"),
            shift.paused_at.as_deref().unwrap_or("?"),
            note.map(|n| format!(": {n}")).unwrap_or_default()
        ),
        Some(&actor.username),
    )?;
    attendance_service::record_event(
        transaction, owner, "resume", mark.method_for(forced), mark.qr_token_id, Some(shift.id), None,
    )?;
    shift_repo::find_by_id(transaction, shift.id)?
        .ok_or_else(|| AppError::NotFound("resumed shift".into()))
}
