//! Read-only shift views: one shift's sessions, a user's current shift, and
//! the per-shift working-hours rows behind attendance and shift history.

use std::path::Path;

use chrono::NaiveDate;

use crate::db::{self, repositories::{shift_repo, shift_session_repo}};
use crate::errors::AppError;
use crate::models::role::{Capability, RoleProfile};
use crate::models::shift::{Shift, ShiftState, ShiftWorkQuery, ShiftWorkRow};
use crate::models::user::SessionUser;

use super::domain;

const MAX_RANGE_DAYS: i64 = 366;

/// Status, sessions and worked minutes of one shift. The owner, an admin or
/// finance may read it.
pub fn get_shift_state(db_path: &Path, shift_id: i64, actor: &SessionUser) -> Result<ShiftState, AppError> {
    let connection = db::open(db_path)?;
    let shift = shift_repo::find_by_id(&connection, shift_id)?
        .ok_or_else(|| AppError::NotFound(format!("shift {shift_id}")))?;
    let allowed = shift.user_id == Some(actor.id)
        || actor.role == RoleProfile::Admin
        || actor.permissions.contains(&Capability::Finance);
    if !allowed {
        return Err(domain("FORBIDDEN", "You can only view your own shift"));
    }
    let sessions = shift_session_repo::list_for_shift(&connection, shift_id)?;
    let (worked_minutes, pause_count) = shift_session_repo::totals_for_shift(&connection, shift_id)?;
    Ok(ShiftState {
        shift_id,
        is_active: sessions.iter().any(|s| s.ended_at.is_none()),
        status: shift.status,
        sessions,
        worked_minutes,
        pause_count,
        late_minutes: shift.late_minutes,
        opened_at: shift.opened_at,
    })
}

/// The shift the user is in now (open or paused), if any.
pub fn get_active_shift_for_user(db_path: &Path, user_id: i64) -> Result<Option<Shift>, AppError> {
    shift_repo::open_for_user(&db::open(db_path)?, user_id)
}

/// Newest open shift of anyone; older tests use it.
#[cfg(test)]
pub fn active(db_path: &Path) -> Result<Option<Shift>, AppError> {
    shift_repo::any_open(&db::open(db_path)?)
}

/// Shifts with worked and late minutes over a business-date range. Admins see
/// everyone (or one user); everyone else sees only their own shifts.
pub fn list_work(db_path: &Path, query: ShiftWorkQuery, actor: &SessionUser) -> Result<Vec<ShiftWorkRow>, AppError> {
    let parse = |value: &str, field: &str| {
        NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
            .map_err(|_| AppError::Validation(format!("{field} must be a YYYY-MM-DD date")))
    };
    let from = parse(&query.from, "from")?;
    let to = parse(&query.to, "to")?;
    if to < from {
        return Err(AppError::Validation("to must not be before from".into()));
    }
    if (to - from).num_days() > MAX_RANGE_DAYS {
        return Err(AppError::Validation("Choose a range of one year or less".into()));
    }
    let user_id = if actor.role == RoleProfile::Admin { query.user_id } else { Some(actor.id) };
    shift_session_repo::work_rows(
        &db::open(db_path)?,
        &from.format("%Y-%m-%d").to_string(),
        &to.format("%Y-%m-%d").to_string(),
        user_id,
    )
}
