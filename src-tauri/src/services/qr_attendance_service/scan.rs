//! A phone scan or a typed station code: work out what it should do, spend the
//! token and do it in one transaction. Also the shared `perform` used by admin
//! overrides.

use std::net::IpAddr;
use std::path::Path;

use rusqlite::Connection;

use crate::db::{self, repositories::{attendance_event_repo, attendance_override_repo, attendance_repo, shift_repo}};
use crate::errors::AppError;
use crate::models::qr_attendance::{AttendanceAction as Action, AttendanceState, ScanQr, ScanResult};
use crate::models::user::SessionUser;
use crate::services::events::EventBus;
use crate::services::shift_service::{self, Mark};
use crate::services::attendance_service;

use super::perform::{message_for, perform, Perform};
use super::{after_attempt, announce_spent, consume_in, domain, ensure_live, ensure_on_lan, method_of, settings_in};

pub fn state_in(connection: &Connection, user_id: i64) -> Result<AttendanceState, AppError> {
    let settings = settings_in(connection)?;
    let open = attendance_repo::find_open(connection, user_id)?;
    let attendance_paused = match &open {
        Some(open) => attendance_event_repo::is_paused_since(connection, user_id, &open.check_in_at)?,
        None => false,
    };
    let shift = shift_repo::open_for_user(connection, user_id)?;
    let shift_state = match &shift {
        Some(shift) => Some(shift_service::state_of(connection, shift)?.to_owned()),
        None => None,
    };
    let paused = attendance_paused || shift_state.as_deref() == Some("paused");
    let checked_in = open.is_some();
    Ok(AttendanceState {
        checked_in,
        paused,
        check_in_at: open.map(|open| open.check_in_at),
        shift_id: shift.map(|shift| shift.id),
        choices: choices_for(checked_in, paused, shift_state.is_some()),
        shift_state,
        worked: attendance_service::worked_today_in(connection, user_id)?,
        pending_override: attendance_override_repo::pending_for_user(connection, user_id)?,
        qr_enabled: settings.enabled,
    })
}

/// What a scan could do now. Anyone with an open shift ends the day with a
/// shift close (which checks them out), never a bare check-out.
pub fn choices_for(checked_in: bool, paused: bool, has_shift: bool) -> Vec<Action> {
    let end = if has_shift { Action::ShiftClose } else { Action::CheckOut };
    match (checked_in, paused, has_shift) {
        (_, true, _) => vec![Action::Resume, end],
        (false, false, false) => vec![Action::CheckIn],
        (false, false, true) => vec![Action::CheckIn, Action::Pause, end],
        (true, false, _) => vec![Action::Pause, end],
    }
}

/// Picked without asking: arriving checks in, a paused person resumes.
fn automatic(state: &AttendanceState) -> Option<Action> {
    if !state.checked_in && state.shift_id.is_none() {
        Some(Action::CheckIn)
    } else if state.paused {
        Some(Action::Resume)
    } else if !state.checked_in {
        Some(Action::CheckIn)
    } else {
        None
    }
}

pub fn attendance_state(db_path: &Path, user_id: i64) -> Result<AttendanceState, AppError> {
    state_in(&db::open(db_path)?, user_id)
}

pub fn scan(
    db_path: &Path,
    events: Option<&EventBus>,
    actor: &SessionUser,
    input: ScanQr,
    client_ip: IpAddr,
) -> Result<ScanResult, AppError> {
    let mut spent = None;
    let result = scan_inner(db_path, actor, input, client_ip, &mut spent);
    let result = after_attempt(db_path, actor.id, result);
    if let (Ok(_), Some(token), Some(events)) = (&result, spent, events) {
        announce_spent(events, &token);
    }
    result
}

fn scan_inner(
    db_path: &Path,
    actor: &SessionUser,
    input: ScanQr,
    client_ip: IpAddr,
    spent: &mut Option<crate::db::repositories::qr_attendance_repo::SpentToken>,
) -> Result<ScanResult, AppError> {
    let proof = input
        .token
        .as_deref()
        .or(input.code.as_deref())
        .map(str::trim)
        .filter(|proof| !proof.is_empty())
        .ok_or_else(super::required)?
        .to_owned();
    let mut connection = db::open(db_path)?;
    let settings = settings_in(&connection)?;
    if !settings.enabled {
        return Err(domain("QR_DISABLED", "QR attendance is switched off in Settings → Attendance."));
    }
    ensure_on_lan(&settings, client_ip)?;
    super::ensure_not_locked(&connection, actor.id, &proof)?;
    ensure_live(&connection, &proof)?;
    let state = state_in(&connection, actor.id)?;
    let action = match input.action.or_else(|| automatic(&state)) {
        Some(action) => action,
        None => {
            return Err(AppError::with_data(
                "QR_ACTION_REQUIRED",
                "Choose what to do.",
                serde_json::json!({ "choices": state.choices }),
            ))
        }
    };
    let transaction = connection.transaction()?;
    let token = consume_in(&transaction, actor, &proof, action, client_ip)?;
    let job = Perform {
        actor,
        mark: Mark::qr(method_of(&proof), token.id),
        ip: client_ip,
        closing_cash_paise: input.closing_cash_paise,
        notes: input.notes,
        pause_reason: input.pause_reason,
    };
    perform(&transaction, actor.id, action, &job)?;
    transaction.commit()?;
    *spent = Some(token);
    let state = state_in(&connection, actor.id)?;
    Ok(ScanResult { action, message: message_for(action, &state), state })
}

