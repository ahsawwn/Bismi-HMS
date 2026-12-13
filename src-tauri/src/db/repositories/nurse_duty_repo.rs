//! Nurse duty status (on/paused/off), its append-only log, home-visit nurse
//! assignment on visits, and the on-duty nurse list for reception. No column
//! here carries money.

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;
use crate::models::nurse_duty::{NurseHomeVisit, NurseOption};

pub struct StoredDuty {
    pub status: String,
    pub reason: Option<String>,
    pub changed_at: Option<String>,
}

/// The stored column plus the newest log row's reason/time (if any).
pub fn stored(connection: &Connection, user_id: i64) -> Result<StoredDuty, AppError> {
    let status: String = connection.query_row(
        "SELECT nurse_duty_status FROM users WHERE id = ?1",
        params![user_id],
        |row| row.get(0),
    )?;
    let (reason, changed_at) = connection
        .query_row(
            "SELECT reason, changed_at FROM nurse_duty_log
              WHERE user_id = ?1 ORDER BY id DESC LIMIT 1",
            params![user_id],
            |row| Ok((row.get::<_, Option<String>>(0)?, row.get::<_, Option<String>>(1)?)),
        )
        .optional()?
        .unwrap_or((None, None));
    Ok(StoredDuty { status, reason, changed_at })
}

/// Sets the column and appends the log row in one call; `on`/`paused`/`off`.
pub fn set(connection: &Connection, user_id: i64, status: &str, reason: Option<&str>) -> Result<(), AppError> {
    connection.execute(
        "UPDATE users SET nurse_duty_status = ?2 WHERE id = ?1",
        params![user_id, status],
    )?;
    connection.execute(
        "INSERT INTO nurse_duty_log (user_id, status, reason) VALUES (?1, ?2, ?3)",
        params![user_id, status, reason],
    )?;
    Ok(())
}

/// Whether `staff_id` is the nurse on a visit currently out on a home visit
/// (started, not ended, not cancelled) — the duty-pause override.
pub fn on_active_home_visit(connection: &Connection, staff_id: i64) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM visits
           WHERE home_visit_nurse_id = ?1 AND visit_type = 'home_visit'
             AND home_visit_started_at IS NOT NULL AND home_visit_ended_at IS NULL
             AND status <> 'cancelled')",
        params![staff_id],
        |row| row.get(0),
    )?)
}

/// Active nurses currently on duty (`on`), for reception's assignment picker.
/// A nurse on an active home visit is off-site and left out too.
pub fn list_on_duty(connection: &Connection) -> Result<Vec<NurseOption>, AppError> {
    let mut statement = connection.prepare(
        "SELECT u.id, u.staff_id, u.display_name FROM users u
          JOIN roles r ON r.code = u.role
          WHERE r.profile = 'nurse' AND u.active = 1 AND u.nurse_duty_status = 'on'
            AND NOT EXISTS (
              SELECT 1 FROM visits v
               WHERE v.home_visit_nurse_id = u.staff_id AND v.visit_type = 'home_visit'
                 AND v.home_visit_started_at IS NOT NULL AND v.home_visit_ended_at IS NULL
                 AND v.status <> 'cancelled')
          ORDER BY u.display_name COLLATE NOCASE",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(NurseOption { user_id: row.get(0)?, staff_id: row.get(1)?, name: row.get(2)? })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Whether `staff_id` is an active nurse currently on duty — reception's
/// check before assigning one to a home visit.
pub fn is_on_duty_nurse(connection: &Connection, staff_id: i64) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM users u JOIN roles r ON r.code = u.role
           WHERE u.staff_id = ?1 AND r.profile = 'nurse' AND u.active = 1 AND u.nurse_duty_status = 'on')",
        params![staff_id],
        |row| row.get(0),
    )?)
}

pub struct HomeVisitRow {
    pub visit_type: String,
    pub status: String,
    pub home_visit_nurse_id: Option<i64>,
    pub home_visit_started_at: Option<String>,
    pub home_visit_ended_at: Option<String>,
}

pub fn home_visit_row(connection: &Connection, visit_id: i64) -> Result<Option<HomeVisitRow>, AppError> {
    Ok(connection
        .query_row(
            "SELECT visit_type, status, home_visit_nurse_id, home_visit_started_at, home_visit_ended_at
               FROM visits WHERE id = ?1",
            params![visit_id],
            |row| {
                Ok(HomeVisitRow {
                    visit_type: row.get(0)?,
                    status: row.get(1)?,
                    home_visit_nurse_id: row.get(2)?,
                    home_visit_started_at: row.get(3)?,
                    home_visit_ended_at: row.get(4)?,
                })
            },
        )
        .optional()?)
}

pub fn start_home_visit(connection: &Connection, visit_id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE visits SET home_visit_started_at = datetime('now', 'localtime') WHERE id = ?1",
        params![visit_id],
    )?;
    Ok(())
}

pub fn complete_home_visit(connection: &Connection, visit_id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE visits SET home_visit_ended_at = datetime('now', 'localtime') WHERE id = ?1",
        params![visit_id],
    )?;
    Ok(())
}

/// This nurse's home visits that are not yet completed (scheduled or in
/// progress), for the banner on their home screen.
pub fn my_home_visits(connection: &Connection, staff_id: i64) -> Result<Vec<NurseHomeVisit>, AppError> {
    let mut statement = connection.prepare(
        "SELECT v.id, v.patient_name, v.home_visit_scheduled_at, v.home_visit_started_at, v.home_visit_address
           FROM visits v
          WHERE v.home_visit_nurse_id = ?1 AND v.visit_type = 'home_visit'
            AND v.status <> 'cancelled' AND v.home_visit_ended_at IS NULL
          ORDER BY v.home_visit_scheduled_at IS NULL, v.home_visit_scheduled_at",
    )?;
    let rows = statement.query_map(params![staff_id], |row| {
        Ok(NurseHomeVisit {
            visit_id: row.get(0)?,
            patient_name: row.get(1)?,
            scheduled_at: row.get(2)?,
            started_at: row.get(3)?,
            address: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Reception assigning a nurse at visit creation (optional; `None` leaves it
/// unset, same as before this feature existed).
pub fn set_home_visit_nurse(connection: &Connection, visit_id: i64, nurse_staff_id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE visits SET home_visit_nurse_id = ?2 WHERE id = ?1",
        params![visit_id, nurse_staff_id],
    )?;
    Ok(())
}

/// The safety-profile of a user (`nurse`, `doctor`, ...), for the
/// check-in/check-out duty sync — avoids a `SessionUser` dependency inside
/// `attendance_service::record_event`.
pub fn role_profile_of(connection: &Connection, user_id: i64) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT r.profile FROM users u JOIN roles r ON r.code = u.role WHERE u.id = ?1",
            params![user_id],
            |row| row.get(0),
        )
        .optional()?)
}
