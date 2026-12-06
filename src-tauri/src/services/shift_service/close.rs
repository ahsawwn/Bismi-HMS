//! Final close. The owner needs a reception-issued OTP (spent in the same
//! transaction, and it checks them out); an admin closes any shift without
//! one. The stale-shift sweep closes shifts nobody closed within 12 hours.

use std::net::IpAddr;
use std::path::Path;

use crate::db::{self, repositories::{shift_repo, shift_session_repo}};
use crate::errors::AppError;
use crate::models::role::RoleProfile;
use crate::models::shift::{CloseShift, Shift};
use crate::models::user::SessionUser;
use crate::services::{attendance_service, audit_service, otp_service};

use super::{domain, require_shift, validate_money};

/// Matches the session lifetime: a shift older than this was abandoned.
pub const STALE_HOURS: i64 = 12;

pub fn close(
    db_path: &Path,
    input: CloseShift,
    actor: &SessionUser,
    client_ip: IpAddr,
) -> Result<Shift, AppError> {
    let result = close_inner(db_path, input, actor, client_ip);
    otp_service::after_attempt(db_path, actor.id, result)
}

fn close_inner(
    db_path: &Path,
    input: CloseShift,
    actor: &SessionUser,
    client_ip: IpAddr,
) -> Result<Shift, AppError> {
    let is_admin = actor.role == RoleProfile::Admin;
    if !is_admin && input.otp_code.as_deref().is_none_or(|code| code.trim().is_empty()) {
        return Err(otp_service::required());
    }
    validate_money(input.actual_cash_paise, "actual cash")?;

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let shift = require_shift(&transaction, input.shift_id)?;
    let own = shift.user_id == Some(actor.id);
    if !own && !is_admin {
        return Err(domain("FORBIDDEN", "You can only close your own shift"));
    }
    assert_no_open_visits(&transaction, shift.id)?;
    let otp_id = match (is_admin, input.otp_code.as_deref()) {
        (false, Some(code)) => Some(otp_service::consume_in(&transaction, actor.id, code)?),
        _ => None,
    };
    if let Some(session) = shift_session_repo::running_for_shift(&transaction, shift.id)? {
        shift_session_repo::end(&transaction, session.id, "closed", Some(input.actual_cash_paise))?;
    }
    let reason = if own { "closed" } else { "forced" };
    let notes = input.notes.as_deref();
    let shift = shift_repo::close_with(
        &transaction,
        shift.id,
        Some(input.actual_cash_paise),
        notes,
        &actor.username,
        reason,
    )?;
    if let Some(otp_id) = otp_id {
        attendance_service::check_out_in(&transaction, actor.id, client_ip, otp_id)?;
    }
    audit_service::record_in(
        &transaction,
        if own { "shift.close" } else { "shift.force_close" },
        "shift",
        Some(&shift.id.to_string()),
        &format!(
            "Closed {} shift of {} for {} with {} paisa counted, {} min worked",
            shift.shift_type,
            shift.opened_by.as_deref().unwrap_or("unknown"),
            shift.business_date,
            input.actual_cash_paise,
            shift.total_worked_minutes
        ),
        Some(&actor.username),
    )?;
    transaction.commit()?;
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
