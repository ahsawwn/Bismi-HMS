//! Final close. The owner proves they are at reception with the attendance
//! station's QR (scanned, or its 6-digit code typed), or — while QR is off or
//! the OTP fallback is on — a reception-issued OTP. The proof is spent in the
//! same transaction, and the close checks the owner out. An admin closes any
//! shift without one. The stale-shift sweep closes shifts nobody closed
//! within 12 hours.

use std::net::IpAddr;
use std::path::Path;

use rusqlite::Connection;

use crate::db::{self, repositories::{shift_repo, shift_session_repo}};
use crate::errors::AppError;
use crate::models::qr_attendance::AttendanceAction;
use crate::models::role::RoleProfile;
use crate::models::shift::{CloseShift, Shift};
use crate::models::user::SessionUser;
use crate::services::events::EventBus;
use crate::services::{attendance_service, audit_service, otp_service, qr_attendance_service as qr};

use super::{domain, require_shift, validate_money, Mark};

/// Matches the session lifetime: a shift older than this was abandoned.
pub const STALE_HOURS: i64 = 12;

#[cfg(test)]
pub fn close(
    db_path: &Path,
    input: CloseShift,
    actor: &SessionUser,
    client_ip: IpAddr,
) -> Result<Shift, AppError> {
    close_notifying(db_path, None, input, actor, client_ip)
}

/// `events` lets the attendance station refresh at once when its code is spent.
pub fn close_notifying(
    db_path: &Path,
    events: Option<&EventBus>,
    input: CloseShift,
    actor: &SessionUser,
    client_ip: IpAddr,
) -> Result<Shift, AppError> {
    let mut spent = None;
    let result = close_inner(db_path, input, actor, client_ip, &mut spent);
    let result = otp_service::after_attempt(db_path, actor.id, result);
    let result = qr::after_attempt(db_path, actor.id, result);
    if let (Ok(_), Some(token), Some(events)) = (&result, spent, events) {
        qr::announce_spent(events, &token);
    }
    result
}

fn close_inner(
    db_path: &Path,
    input: CloseShift,
    actor: &SessionUser,
    client_ip: IpAddr,
    spent: &mut Option<crate::db::repositories::qr_attendance_repo::SpentToken>,
) -> Result<Shift, AppError> {
    let is_admin = actor.role == RoleProfile::Admin;
    // Part A: reception closes its own shift by button, no QR/OTP proof —
    // never extended to doctor/lab/nurse/cleaner.
    let qr_code = input.qr_code.as_deref().map(str::trim).filter(|code| !code.is_empty());
    let otp_code = input.otp_code.as_deref().map(str::trim).filter(|code| !code.is_empty());
    let reception_button = actor.role == RoleProfile::Reception && qr_code.is_none() && otp_code.is_none();
    validate_money(input.actual_cash_paise, "actual cash")?;

    let mut connection = db::open(db_path)?;
    let settings = qr::settings_in(&connection)?;
    if !is_admin && !reception_button && qr_code.is_none() && otp_code.is_none() {
        return Err(if settings.enabled { qr::required() } else { otp_service::required() });
    }
    let transaction = connection.transaction()?;
    let shift = require_shift(&transaction, input.shift_id)?;
    if shift.user_id != Some(actor.id) && !is_admin {
        return Err(domain("FORBIDDEN", "You can only close your own shift"));
    }
    assert_no_open_visits(&transaction, shift.id)?;
    let (mark, otp_id) = match (is_admin, reception_button, qr_code, otp_code) {
        (true, _, _, _) => (Mark::default(), None),
        (false, true, _, _) => (Mark::with_method("manual"), None),
        (false, false, Some(code), _) => {
            let token = qr::consume_in(&transaction, actor, code, AttendanceAction::ShiftClose, client_ip)?;
            let mark = Mark::qr(qr::method_of(code), token.id);
            *spent = Some(token);
            (mark, None)
        }
        (false, false, None, Some(code)) => {
            qr::ensure_otp_allowed(&settings)?;
            (Mark::with_method("otp"), Some(otp_service::consume_in(&transaction, actor.id, code)?))
        }
        (false, false, None, None) => unreachable!("checked above"),
    };
    let checkout = !is_admin;
    let shift = close_in(&transaction, &input, actor, client_ip, mark, otp_id, checkout)?;
    transaction.commit()?;
    Ok(shift)
}

/// The close itself, inside the caller's transaction, once the proof is spent.
/// `checkout` checks the shift's owner out and writes their `shift_close`
/// attendance event.
pub(crate) fn close_in(
    transaction: &Connection,
    input: &CloseShift,
    actor: &SessionUser,
    client_ip: IpAddr,
    mark: Mark,
    otp_id: Option<i64>,
    checkout: bool,
) -> Result<Shift, AppError> {
    validate_money(input.actual_cash_paise, "actual cash")?;
    let shift = require_shift(transaction, input.shift_id)?;
    let own = shift.user_id == Some(actor.id);
    assert_no_open_visits(transaction, shift.id)?;
    if let Some(session) = shift_session_repo::running_for_shift(transaction, shift.id)? {
        shift_session_repo::end(transaction, session.id, "closed", Some(input.actual_cash_paise))?;
    }
    let reason = if own { "closed" } else { "forced" };
    let shift = shift_repo::close_with(
        transaction,
        shift.id,
        Some(input.actual_cash_paise),
        input.notes.as_deref(),
        &actor.username,
        reason,
    )?;
    if let (true, Some(owner)) = (checkout, shift.user_id) {
        attendance_service::check_out_in(transaction, owner, client_ip, otp_id)?;
        attendance_service::record_event(
            transaction, owner, "shift_close", mark.method_for(!own), mark.qr_token_id, Some(shift.id), None,
        )?;
    }
    audit_service::record_in(
        transaction,
        if own { "shift.close" } else { "shift.force_close" },
        "shift",
        Some(&shift.id.to_string()),
        &format!(
            "Closed {} shift of {} for {} with {} paisa counted, {} min worked{}",
            shift.shift_type,
            shift.opened_by.as_deref().unwrap_or("unknown"),
            shift.business_date,
            input.actual_cash_paise,
            shift.total_worked_minutes,
            mark.method.map(|method| format!(" ({method})")).unwrap_or_default()
        ),
        Some(&actor.username),
    )?;
    Ok(shift)
}

/// Open visits post to this shift, so it cannot close under them.
pub(super) fn assert_no_open_visits(connection: &rusqlite::Connection, shift_id: i64) -> Result<(), AppError> {
    let open_visits = shift_repo::open_visit_ids(connection, shift_id)?;
    if open_visits.is_empty() {
        return Ok(());
    }
    let ids = open_visits.iter().map(i64::to_string).collect::<Vec<_>>().join(", ");
    Err(AppError::Domain {
        code: "SHIFT_HAS_OPEN_VISITS",
        message: format!("Complete or cancel these visits before closing the shift: {ids}"),
    })
}

/// Server-initiated, so no OTP: closes every shift opened more than
/// `STALE_HOURS` ago (a crash, or a user who never closed). Runs at startup and
/// from the worker. Returns the closed shift ids.
pub fn auto_close_stale_shifts(db_path: &Path) -> Result<Vec<i64>, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let ids = shift_session_repo::stale_shift_ids(&transaction, STALE_HOURS)?;
    for &id in &ids {
        if let Some(session) = shift_session_repo::running_for_shift(&transaction, id)? {
            shift_session_repo::end(&transaction, session.id, "auto", None)?;
        }
        let note = format!("Closed automatically: open for more than {STALE_HOURS} hours");
        let shift = shift_repo::close_with(&transaction, id, None, Some(&note), "system", "auto")?;
        audit_service::record_in(
            &transaction,
            "shift.auto_close",
            "shift",
            Some(&id.to_string()),
            &format!(
                "Auto-closed {} shift of {} for {} after {STALE_HOURS} hours ({} min worked)",
                shift.shift_type,
                shift.opened_by.as_deref().unwrap_or("unknown"),
                shift.business_date,
                shift.total_worked_minutes
            ),
            Some("system"),
        )?;
    }
    transaction.commit()?;
    Ok(ids)
}
