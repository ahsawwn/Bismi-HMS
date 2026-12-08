//! Per-user shifts. A shift is one user's working period with its own cash
//! drawer; it holds one or more sessions (pause ends one, resume starts the
//! next). A user may open many shifts a day, one at a time. Money and stock
//! actions need a running session (`require_active_session`); reads never do.

use std::path::Path;

use chrono::NaiveDate;

use crate::db::{
    self,
    repositories::{shift_repo, shift_session_repo},
};
use crate::errors::AppError;
use crate::models::role::Capability;
use crate::models::shift::{Shift, ShiftContext};
use crate::models::user::SessionUser;
use crate::services::audit_service;

mod close;
mod gate;
mod late;
mod open;
mod oversight;
mod pause;
mod recover;
mod recovery;
mod state;
pub mod worker;

pub use close::auto_close_stale_shifts;
#[cfg(test)]
pub use close::close;
#[cfg(test)]
pub use open::open_for_test;
#[cfg(test)]
pub use open::open;
pub use open::open_for_signed_in;
#[cfg(test)]
pub use open::open_at;
// The id form is for callers holding a SessionUser; current callers only know usernames.
#[allow(unused_imports)]
pub use gate::require_active_session;
pub use gate::{require_active_session_named, require_active_shift_named};
pub use oversight::{
    cashier_for, force_close_shift, force_pause_shift, force_resume_shift, list_active_shifts,
    list_shifts_range,
};
pub use close::close_notifying;
pub(crate) use close::close_in;
pub use pause::{pause_shift, resume_shift};
pub(crate) use pause::{pause_in, resume_in};
pub use recover::{close_orphaned_shift, resume_orphaned_shift};
pub use recovery::{pause_after_logout, pause_signed_out_shifts, state_of};
#[cfg(test)]
pub use state::active;
pub use state::{get_active_shift_for_user, get_shift_state, list_work};

#[cfg(test)]
mod delete_tests;
#[cfg(test)]
mod gate_tests;
#[cfg(test)]
mod oversight_tests;
#[cfg(test)]
mod recovery_tests;
#[cfg(test)]
mod tests;

/// Roles that hold a drawer or stock and so work in shifts: the desk, the
/// pharmacy and finance. Clinical-only roles never open one.
pub fn holds_shifts(user: &SessionUser) -> bool {
    user.permissions
        .iter()
        .any(|c| matches!(c, Capability::Desk | Capability::Pharmacy | Capability::Finance))
}

/// The shift a role works against: its own for shift holders, otherwise the
/// newest open one in the hospital (doctors and lab follow the desk's day).
fn shift_for(connection: &rusqlite::Connection, user: &SessionUser) -> Result<Option<Shift>, AppError> {
    if holds_shifts(user) {
        shift_repo::open_for_user(connection, user.id)
    } else {
        shift_repo::any_open(connection)
    }
}

pub fn active_for(db_path: &Path, user: &SessionUser) -> Result<Option<Shift>, AppError> {
    if holds_shifts(user) {
        return get_active_shift_for_user(db_path, user.id);
    }
    shift_for(&db::open(db_path)?, user)
}

/// Money-free view of the caller's shift for the shared app shell.
pub fn context_for(db_path: &Path, user: &SessionUser) -> Result<Option<ShiftContext>, AppError> {
    let connection = db::open(db_path)?;
    let Some(shift) = shift_for(&connection, user)? else {
        return Ok(None);
    };
    let (worked_minutes, pause_count) = shift_session_repo::totals_for_shift(&connection, shift.id)?;
    let state = state_of(&connection, &shift)?.to_owned();
    Ok(Some(ShiftContext {
        state,
        own: shift.user_id == Some(user.id),
        id: shift.id,
        shift_type: shift.shift_type,
        business_date: shift.business_date,
        opened_at: shift.opened_at,
        status: shift.status,
        paused_at: shift.paused_at,
        pause_reason: shift.pause_reason,
        paused_by: shift.paused_by,
        late_minutes: shift.late_minutes,
        worked_minutes,
        pause_count,
    }))
}

pub fn list(db_path: &Path) -> Result<Vec<Shift>, AppError> {
    shift_repo::list(&db::open(db_path)?)
}

/// Admin-only removal of a mistaken open shift. A closed shift is a financial
/// record, and shifts with visits, expenses or payments are kept for the day book.
pub fn delete(db_path: &Path, id: i64, actor: &str) -> Result<bool, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let shift = shift_repo::find_by_id(&transaction, id)?
        .ok_or_else(|| AppError::NotFound(format!("shift {id}")))?;
    if shift.closed_at.is_some() {
        return Err(AppError::Domain {
            code: "SHIFT_ALREADY_CLOSED",
            message: "A closed shift is a financial record and cannot be deleted".into(),
        });
    }
    if shift_repo::linked_count(&transaction, id)? > 0 {
        return Err(AppError::Domain {
            code: "SHIFT_HAS_RECORDS",
            message: "A shift with visits, expenses or payments is kept for the day book".into(),
        });
    }
    let deleted = shift_repo::delete(&transaction, id)?;
    audit_service::record_in(
        &transaction,
        "shift.delete",
        "shift",
        Some(&id.to_string()),
        &format!("Deleted {} shift for {}", shift.shift_type, shift.business_date),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(deleted)
}

fn validate_date(value: &str) -> Result<(), AppError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map(|_| ())
        .map_err(|_| AppError::Validation("businessDate must be YYYY-MM-DD".into()))
}

fn validate_money(value: i64, label: &str) -> Result<(), AppError> {
    if value < 0 {
        Err(AppError::Validation(format!("{label} cannot be negative")))
    } else {
        Ok(())
    }
}

/// How an attendance-affecting shift action was authorised, for the owner's
/// `attendance_events` row. Default: `manual`, or `admin_override` when an
/// admin acts on someone else's shift.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mark {
    pub method: Option<&'static str>,
    pub qr_token_id: Option<i64>,
}

impl Mark {
    pub fn qr(method: &'static str, token_id: i64) -> Self {
        Self { method: Some(method), qr_token_id: Some(token_id) }
    }

    pub fn with_method(method: &'static str) -> Self {
        Self { method: Some(method), qr_token_id: None }
    }

    pub fn method_for(self, forced: bool) -> &'static str {
        self.method.unwrap_or(if forced { "admin_override" } else { "manual" })
    }
}

fn domain(code: &'static str, message: &str) -> AppError {
    AppError::Domain { code, message: message.into() }
}

fn require_shift(connection: &rusqlite::Connection, shift_id: i64) -> Result<Shift, AppError> {
    if shift_id <= 0 {
        return Err(AppError::Validation("shiftId must be positive".into()));
    }
    let shift = shift_repo::find_by_id(connection, shift_id)?
        .ok_or_else(|| AppError::NotFound(format!("shift {shift_id}")))?;
    if shift.closed_at.is_some() {
        return Err(domain("SHIFT_ALREADY_CLOSED", "This shift is already closed and cannot be changed"));
    }
    Ok(shift)
}
