//! Does an attendance action inside the caller's transaction, once its proof
//! (QR token, station code or admin approval) is in hand.

use std::net::IpAddr;

use chrono::Local;
use rusqlite::Connection;

use crate::db::repositories::{attendance_event_repo, attendance_repo, shift_repo};
use crate::errors::AppError;
use crate::models::qr_attendance::{AttendanceAction as Action, AttendanceState};
use crate::models::shift::{CloseShift, PauseShift, ResumeShift};
use crate::models::user::SessionUser;
use crate::services::attendance_service;
use crate::services::shift_service::{self, Mark};

use super::domain;

/// How the action was authorised, and the extras some actions need.
pub(crate) struct Perform<'a> {
    pub actor: &'a SessionUser,
    pub mark: Mark,
    pub ip: IpAddr,
    pub closing_cash_paise: Option<i64>,
    pub notes: Option<String>,
    pub pause_reason: Option<String>,
}

fn clock() -> String {
    Local::now().format("%H:%M").to_string()
}

pub(super) fn hours(minutes: i64) -> String {
    format!("{}h {}m", minutes / 60, minutes % 60)
}

pub(super) fn message_for(action: Action, state: &AttendanceState) -> String {
    let worked = hours(state.worked.worked_minutes);
    match action {
        Action::CheckIn => format!("Checked in at {}", clock()),
        Action::Pause => format!("Paused at {}. Worked {worked} today", clock()),
        Action::Resume => format!("Resumed at {}", clock()),
        Action::CheckOut => format!("Checked out at {}. Worked {worked} today", clock()),
        Action::ShiftClose => format!("Shift closed. Worked {worked}"),
    }
}

/// Does the action for `user_id` inside the caller's transaction. `job.actor`
/// is the user themself (scan) or the approving admin (override).
pub(super) fn perform(connection: &Connection, user_id: i64, action: Action, job: &Perform<'_>) -> Result<(), AppError> {
    let shift = shift_repo::open_for_user(connection, user_id)?;
    let open = attendance_repo::find_open(connection, user_id)?;
    let attendance_paused = match &open {
        Some(open) => attendance_event_repo::is_paused_since(connection, user_id, &open.check_in_at)?,
        None => false,
    };
    let forced = job.actor.id != user_id;
    let method = job.mark.method_for(forced);
    match action {
        Action::CheckIn => {
            attendance_service::check_in_in(connection, user_id, job.ip, method, job.mark.qr_token_id)?;
        }
        Action::Pause => match &shift {
            Some(shift) if shift.paused_at.is_none() => {
                let reason = job.pause_reason.clone().unwrap_or_else(|| "break".into());
                let input = PauseShift { shift_id: shift.id, reason, notes: job.notes.clone() };
                shift_service::pause_in(connection, input, job.actor, job.mark)?;
            }
            Some(_) => return Err(domain("ALREADY_PAUSED", "You are already paused.")),
            None if open.is_none() => return Err(domain("NOT_CHECKED_IN", "You are not checked in.")),
            None if attendance_paused => return Err(domain("ALREADY_PAUSED", "You are already paused.")),
            None => {
                attendance_service::record_event(connection, user_id, "pause", method, job.mark.qr_token_id, None, job.notes.as_deref())?;
            }
        },
        Action::Resume => match &shift {
            Some(shift) if shift.paused_at.is_some() => {
                shift_service::resume_in(connection, ResumeShift { shift_id: shift.id }, job.actor, None, job.mark)?;
            }
            _ if attendance_paused => {
                attendance_service::record_event(connection, user_id, "resume", method, job.mark.qr_token_id, shift.as_ref().map(|s| s.id), None)?;
            }
            _ => return Err(domain("NOT_PAUSED", "You are not paused.")),
        },
        Action::CheckOut => {
            if shift.is_some() {
                return Err(domain("SHIFT_STILL_OPEN", "Your shift is still open. Choose Close shift instead."));
            }
            let open = attendance_service::require_open(connection, user_id)?;
            attendance_repo::check_out(connection, open.id, &job.ip.to_string(), None)?;
            attendance_service::record_event(connection, user_id, "check_out", method, job.mark.qr_token_id, None, job.notes.as_deref())?;
        }
        Action::ShiftClose => {
            let shift = shift.ok_or_else(|| domain("NO_OPEN_SHIFT", "You have no open shift to close."))?;
            let cash = job
                .closing_cash_paise
                .ok_or_else(|| AppError::Validation("Enter the cash counted in the drawer".into()))?;
            let input = CloseShift {
                shift_id: shift.id,
                actual_cash_paise: cash,
                notes: job.notes.clone(),
                otp_code: None,
                qr_code: None,
            };
            shift_service::close_in(connection, &input, job.actor, job.ip, job.mark, None, true)?;
        }
    }
    Ok(())
}
