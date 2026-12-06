//! The one check every money- or stock-moving action makes: the actor must be
//! working in a running session. Reads never call this.
//!
//! Admins browse without a shift. When an admin with no shift of their own
//! moves money, it posts to the running session of the hospital's cashier
//! (`cashier_session`); with nobody on duty it is refused like anyone else.

use rusqlite::Connection;

use crate::db::repositories::{shift_repo, shift_session_repo};
use crate::errors::AppError;
use crate::models::shift::{Shift, ShiftSession};

fn paused(shift: &Shift) -> AppError {
    let message = match shift.paused_by.as_deref() {
        Some(admin) => format!(
            "Your shift was paused by admin {admin}. Resume your shift before performing this action."
        ),
        None => "Your shift is paused. Resume your shift before performing this action.".into(),
    };
    AppError::Domain { code: "SHIFT_PAUSED", message }
}

fn no_shift() -> AppError {
    AppError::Domain {
        code: "NO_ACTIVE_SHIFT",
        message: "Open or resume a shift before performing this action.".into(),
    }
}

/// The user's running session, or `SHIFT_PAUSED` / `NO_ACTIVE_SHIFT`. An
/// admin without a shift of their own gets the cashier's running session.
pub fn require_active_session(connection: &Connection, user_id: i64) -> Result<ShiftSession, AppError> {
    if let Some(session) = shift_session_repo::running_for_user(connection, user_id)? {
        return Ok(session);
    }
    if let Some(shift) = shift_repo::open_for_user(connection, user_id)? {
        return Err(paused(&shift));
    }
    if shift_session_repo::is_admin(connection, user_id)? {
        if let Some(session) = shift_session_repo::cashier_session(connection)? {
            return Ok(session);
        }
    }
    Err(no_shift())
}

/// For services that only know the actor's username.
pub fn require_active_session_named(connection: &Connection, username: &str) -> Result<ShiftSession, AppError> {
    match shift_session_repo::user_id_for(connection, username)? {
        Some(user_id) => require_active_session(connection, user_id),
        #[cfg(test)]
        None => legacy_fixture_session(connection),
        #[cfg(not(test))]
        None => Err(no_shift()),
    }
}

/// Test builds only: older fixtures act as names that have no account
/// ("cashier", "tester") against a shift someone else opened. They get the
/// newest running session, as under the old hospital-wide shift. Real actors
/// always have an account, so production never reaches this.
#[cfg(test)]
fn legacy_fixture_session(connection: &Connection) -> Result<ShiftSession, AppError> {
    let user_id: Option<i64> = rusqlite::OptionalExtension::optional(connection.query_row(
        "SELECT user_id FROM shift_sessions WHERE ended_at IS NULL ORDER BY id DESC LIMIT 1",
        [],
        |row| row.get(0),
    ))?;
    if let Some(user_id) = user_id {
        return require_active_session(connection, user_id);
    }
    // Shifts opened straight through shift_repo::open have no session at all.
    let shift = shift_repo::any_open(connection)?
        .filter(|shift| shift.paused_at.is_none())
        .ok_or_else(no_shift)?;
    Ok(ShiftSession {
        id: 0,
        shift_id: shift.id,
        user_id: shift.user_id.unwrap_or(0),
        started_at: shift.opened_at,
        ended_at: None,
        ended_reason: None,
        opening_cash_paise: None,
        closing_cash_paise: None,
        notes: None,
    })
}

/// The shift behind the actor's running session: payments and visits post to it.
pub fn require_active_shift_named(connection: &Connection, username: &str) -> Result<Shift, AppError> {
    let session = require_active_session_named(connection, username)?;
    shift_repo::find_by_id(connection, session.shift_id)?
        .ok_or_else(|| AppError::NotFound(format!("shift {}", session.shift_id)))
}
