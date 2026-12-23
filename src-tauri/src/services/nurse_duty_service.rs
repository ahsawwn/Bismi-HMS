//! Nurse duty pause for leaving hospital premises. No GPS, no auto-pause on
//! leaving WiFi (unreliable indoors, drains battery, privacy) — the nurse
//! flips this by hand. `on`/`off` otherwise come from attendance check-in and
//! check-out (`attendance_service::record_event`), which log here too, so
//! this service only ever toggles `on <-> paused`. An active home visit
//! (`visits.home_visit_nurse_id`/`home_visit_started_at`/`_ended_at`)
//! overrides a stored `paused` for display and for reception's picker: the
//! nurse is working, just off-site — pause only hides a nurse from a new
//! walk-in assignment.

use std::path::Path;

use rusqlite::Connection;

use crate::db::{self, repositories::nurse_duty_repo};
use crate::errors::AppError;
use crate::models::nurse_duty::{HomeVisitDetail, NurseDutyStatus, NurseHomeVisit, NurseOption};
use crate::models::user::{Role, SessionUser};

const REASON_MAX: usize = 100;

fn require_nurse(actor: &SessionUser) -> Result<i64, AppError> {
    if actor.role != Role::Nurse {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Only a nurse changes their own duty status".into(),
        });
    }
    Ok(actor.id)
}

fn not_checked_in() -> AppError {
    AppError::Domain {
        code: "NOT_CHECKED_IN",
        message: "Check in first — duty pause/resume needs an open attendance check-in today".into(),
    }
}

pub fn get_my_duty_status(db_path: &Path, actor: &SessionUser) -> Result<NurseDutyStatus, AppError> {
    let connection = db::open(db_path)?;
    effective(&connection, actor)
}

fn effective(connection: &Connection, actor: &SessionUser) -> Result<NurseDutyStatus, AppError> {
    let stored = nurse_duty_repo::stored(connection, actor.id)?;
    let on_home_visit = match actor.staff_id {
        Some(staff_id) => nurse_duty_repo::on_active_home_visit(connection, staff_id)?,
        None => false,
    };
    Ok(NurseDutyStatus {
        status: if on_home_visit { "on".into() } else { stored.status },
        reason: stored.reason,
        on_home_visit,
        changed_at: stored.changed_at,
    })
}

/// `status` is `on` (resume) or `paused` (leaving premises); `off` is only
/// ever set by `attendance_service` on checkout, never from this entry point.
pub fn set_my_duty_status(
    db_path: &Path,
    actor: &SessionUser,
    status: &str,
    reason: Option<String>,
) -> Result<NurseDutyStatus, AppError> {
    let user_id = require_nurse(actor)?;
    if !matches!(status, "on" | "paused") {
        return Err(AppError::Validation("status must be on or paused".into()));
    }
    let reason = reason.map(|value| value.trim().to_owned()).filter(|value| !value.is_empty());
    if reason.as_ref().is_some_and(|value| value.chars().count() > REASON_MAX) {
        return Err(AppError::Validation(format!("reason must be at most {REASON_MAX} characters")));
    }
    let connection = db::open(db_path)?;
    let current = nurse_duty_repo::stored(&connection, user_id)?.status;
    if current == "off" {
        return Err(not_checked_in());
    }
    if current == status {
        return effective(&connection, actor);
    }
    nurse_duty_repo::set(&connection, user_id, status, reason.as_deref())?;
    effective(&connection, actor)
}

/// Reception's nurse picker for a visit needing vitals/IV setup.
pub fn list_on_duty_nurses(db_path: &Path) -> Result<Vec<NurseOption>, AppError> {
    nurse_duty_repo::list_on_duty(&db::open(db_path)?)
}

/// The nurse's own home-visit banner: their assigned, not-yet-completed home
/// visits. Empty (not an error) for a nurse with no `staff_id`.
pub fn list_my_home_visits(db_path: &Path, actor: &SessionUser) -> Result<Vec<NurseHomeVisit>, AppError> {
    match actor.staff_id {
        Some(staff_id) => nurse_duty_repo::my_home_visits(&db::open(db_path)?, staff_id),
        None => Ok(Vec::new()),
    }
}

/// Either the nurse or the doctor assigned to the home visit (or admin) may
/// start/complete/read it — whichever of the two actually went. A visit with
/// only a doctor has no nurse to match, and vice versa.
fn require_assigned(connection: &Connection, actor: &SessionUser, visit_id: i64) -> Result<(), AppError> {
    let row = nurse_duty_repo::home_visit_row(connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    if row.visit_type != "home_visit" {
        return Err(AppError::Domain { code: "NOT_A_HOME_VISIT", message: "This visit is not a home visit".into() });
    }
    if row.status == "cancelled" {
        return Err(AppError::Domain { code: "VISIT_CANCELLED", message: "This visit is cancelled".into() });
    }
    if actor.role == Role::Admin {
        return Ok(());
    }
    let is_assigned_nurse =
        actor.role == Role::Nurse && row.home_visit_nurse_id.is_some() && actor.staff_id == row.home_visit_nurse_id;
    let is_assigned_doctor =
        actor.role == Role::Doctor && row.doctor_id.is_some() && actor.doctor_id == row.doctor_id;
    if !is_assigned_nurse && !is_assigned_doctor {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "You are not assigned to this home visit".into(),
        });
    }
    Ok(())
}

/// Starting a home visit never touches `nurse_duty_status`: the stored value
/// (on or paused) is unchanged; `effective()` shows "on" for its duration
/// because the visit itself is active, and reverts the moment it completes.
pub fn start_home_visit(db_path: &Path, actor: &SessionUser, visit_id: i64) -> Result<NurseDutyStatus, AppError> {
    let connection = db::open(db_path)?;
    require_assigned(&connection, actor, visit_id)?;
    let row = nurse_duty_repo::home_visit_row(&connection, visit_id)?.expect("checked above");
    if row.home_visit_started_at.is_some() {
        return Err(AppError::Domain { code: "HOME_VISIT_ALREADY_STARTED", message: "This home visit already started".into() });
    }
    nurse_duty_repo::start_home_visit(&connection, visit_id)?;
    effective(&connection, actor)
}

pub fn complete_home_visit(db_path: &Path, actor: &SessionUser, visit_id: i64) -> Result<NurseDutyStatus, AppError> {
    let connection = db::open(db_path)?;
    require_assigned(&connection, actor, visit_id)?;
    let row = nurse_duty_repo::home_visit_row(&connection, visit_id)?.expect("checked above");
    if row.home_visit_started_at.is_none() {
        return Err(AppError::Domain { code: "HOME_VISIT_NOT_STARTED", message: "This home visit has not started".into() });
    }
    if row.home_visit_ended_at.is_some() {
        return Err(AppError::Domain { code: "HOME_VISIT_ALREADY_COMPLETED", message: "This home visit already completed".into() });
    }
    nurse_duty_repo::complete_home_visit(&connection, visit_id)?;
    effective(&connection, actor)
}

/// The doctor's or nurse's own "Home Visit" screen (tapped from their task).
pub fn get_home_visit(db_path: &Path, actor: &SessionUser, visit_id: i64) -> Result<HomeVisitDetail, AppError> {
    let connection = db::open(db_path)?;
    require_assigned(&connection, actor, visit_id)?;
    nurse_duty_repo::home_visit_detail(&connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))
}

/// Called from `attendance_service::record_event` for `check_in`/`check_out`
/// events; best-effort, never blocks attendance itself.
pub fn sync_from_attendance(connection: &Connection, user_id: i64, event_type: &str) {
    let Ok(Some(profile)) = nurse_duty_repo::role_profile_of(connection, user_id) else { return };
    if profile != "nurse" {
        return;
    }
    let status = match event_type {
        "check_in" => "on",
        "check_out" => "off",
        _ => return,
    };
    let _ = nurse_duty_repo::set(connection, user_id, status, None);
}

#[cfg(test)]
mod tests;
