//! Admin oversight of everyone's shifts: who is on duty, the shift history,
//! force pause / resume / close (no OTP, reason audited), and whose drawer a
//! caller's money goes to.

use std::path::Path;

use crate::db::{self, repositories::{shift_repo, shift_session_repo}};
use crate::errors::AppError;
use crate::models::role::RoleProfile;
use crate::models::shift::{
    ActiveShiftRow, CashierShift, ForceShiftAction, PauseShift, ResumeShift, Shift,
    ShiftHistoryRow, ShiftRangeQuery, ShiftWorkQuery,
};
use crate::models::user::SessionUser;
use crate::services::audit_service;

use super::{close::assert_no_open_visits, domain, holds_shifts, pause, require_shift, state};

fn require_admin(actor: &SessionUser) -> Result<(), AppError> {
    if actor.role == RoleProfile::Admin {
        Ok(())
    } else {
        Err(domain("FORBIDDEN", "Only an admin can oversee shifts"))
    }
}

fn admin_reason(value: &str) -> Result<String, AppError> {
    let reason = value.trim();
    if reason.is_empty() {
        return Err(AppError::Validation("Give a reason for the forced action".into()));
    }
    if reason.chars().count() > 200 {
        return Err(AppError::Validation("reason must be 200 characters or fewer".into()));
    }
    Ok(reason.to_owned())
}

pub fn list_active_shifts(db_path: &Path, actor: &SessionUser) -> Result<Vec<ActiveShiftRow>, AppError> {
    require_admin(actor)?;
    shift_session_repo::active_rows(&db::open(db_path)?)
}

pub fn list_shifts_range(
    db_path: &Path,
    query: ShiftRangeQuery,
    actor: &SessionUser,
) -> Result<Vec<ShiftHistoryRow>, AppError> {
    require_admin(actor)?;
    let work = state::list_work(
        db_path,
        ShiftWorkQuery { from: query.from_date.clone(), to: query.to_date.clone(), user_id: query.user_id },
        actor,
    )?;
    let extras = shift_session_repo::role_and_variance(
        &db::open(db_path)?,
        query.from_date.trim(),
        query.to_date.trim(),
    )?;
    Ok(work
        .into_iter()
        .map(|work| {
            let (role, variance_paise) = extras.get(&work.shift_id).cloned().unwrap_or((None, None));
            ShiftHistoryRow { work, role, variance_paise }
        })
        .collect())
}

pub fn force_pause_shift(db_path: &Path, input: ForceShiftAction, actor: &SessionUser) -> Result<Shift, AppError> {
    require_admin(actor)?;
    let reason = admin_reason(&input.admin_reason)?;
    let notes = format!("Force paused by admin {}: {reason}", actor.username);
    pause::pause_shift(
        db_path,
        PauseShift { shift_id: input.shift_id, reason: "other".into(), notes: Some(notes) },
        actor,
    )
}

pub fn force_resume_shift(db_path: &Path, input: ForceShiftAction, actor: &SessionUser) -> Result<Shift, AppError> {
    require_admin(actor)?;
    let reason = admin_reason(&input.admin_reason)?;
    let note = format!("force resumed by admin {}: {reason}", actor.username);
    pause::resume_with(db_path, ResumeShift { shift_id: input.shift_id }, actor, Some(&note))
}

/// No OTP. The counted cash is the last session's closing count when one was
/// recorded, otherwise none (the shift closes as not counted).
pub fn force_close_shift(db_path: &Path, input: ForceShiftAction, actor: &SessionUser) -> Result<Shift, AppError> {
    require_admin(actor)?;
    let reason = admin_reason(&input.admin_reason)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let shift = require_shift(&transaction, input.shift_id)?;
    assert_no_open_visits(&transaction, shift.id)?;
    let counted = shift_session_repo::list_for_shift(&transaction, shift.id)?
        .iter()
        .rev()
        .find_map(|session| session.closing_cash_paise);
    if let Some(session) = shift_session_repo::running_for_shift(&transaction, shift.id)? {
        shift_session_repo::end(&transaction, session.id, "closed", counted)?;
    }
    let line = format!("Force closed by admin {}: {reason}", actor.username);
    let notes = match shift.notes.as_deref().filter(|n| !n.trim().is_empty()) {
        Some(existing) => format!("{existing}\n{line}"),
        None => line.clone(),
    };
    let closed = shift_repo::close_with(&transaction, shift.id, counted, Some(&notes), &actor.username, "forced")?;
    audit_service::record_in(
        &transaction,
        "shift.force_close",
        "shift",
        Some(&shift.id.to_string()),
        &format!(
            "{line}. {} shift of {} for {}, cash {}, {} min worked",
            closed.shift_type,
            closed.opened_by.as_deref().unwrap_or("unknown"),
            closed.business_date,
            counted.map(|paise| format!("{paise} paisa counted")).unwrap_or_else(|| "not counted".into()),
            closed.total_worked_minutes
        ),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    Ok(closed)
}

/// The shift the caller's payments post to: their own, or for an admin
/// without one, the cashier's running shift. None when there is none.
pub fn cashier_for(db_path: &Path, user: &SessionUser) -> Result<Option<CashierShift>, AppError> {
    let connection = db::open(db_path)?;
    if holds_shifts(user) {
        if let Some(shift) = shift_repo::open_for_user(&connection, user.id)? {
            return Ok(Some(CashierShift {
                shift_id: shift.id,
                user_id: user.id,
                username: user.username.clone(),
                full_name: Some(user.full_name.clone()),
                opened_at: shift.opened_at,
                own: true,
            }));
        }
    }
    if user.role != RoleProfile::Admin {
        return Ok(None);
    }
    let Some(session) = shift_session_repo::cashier_session(&connection)? else {
        return Ok(None);
    };
    let shift = shift_repo::find_by_id(&connection, session.shift_id)?
        .ok_or_else(|| AppError::NotFound(format!("shift {}", session.shift_id)))?;
    let (username, full_name) = shift_session_repo::user_names(&connection, session.user_id)?
        .unwrap_or_else(|| ("unknown".into(), None));
    Ok(Some(CashierShift {
        shift_id: shift.id,
        user_id: session.user_id,
        username,
        full_name,
        opened_at: shift.opened_at,
        own: session.user_id == user.id,
    }))
}
