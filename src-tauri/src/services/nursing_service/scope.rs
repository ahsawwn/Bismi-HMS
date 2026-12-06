//! Ward scoping. A nurse reaches only admissions whose bed is in the ward of
//! their linked staff record; every other role with access is unscoped.
//! Nurses without a ward fail closed (`NO_WARD_ASSIGNED`).

use rusqlite::Connection;

use crate::db::repositories::nursing_repo::{self, StayRow};
use crate::errors::AppError;
use crate::models::user::{Role, SessionUser};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WardScope {
    All,
    Ward(i64),
}

pub fn ward_scope(connection: &Connection, actor: &SessionUser) -> Result<WardScope, AppError> {
    if actor.role != Role::Nurse {
        return Ok(WardScope::All);
    }
    let ward = match actor.staff_id {
        Some(staff_id) => nursing_repo::assigned_ward(connection, staff_id)?,
        None => None,
    };
    ward.map(WardScope::Ward).ok_or_else(|| AppError::Domain {
        code: "NO_WARD_ASSIGNED",
        message: "No ward is assigned to your account. Ask the admin to set one on your staff record."
            .into(),
    })
}

fn forbidden() -> AppError {
    AppError::Domain {
        code: "FORBIDDEN",
        message: "This ward is not assigned to you".into(),
    }
}

pub fn ensure_ward(connection: &Connection, actor: &SessionUser, ward_id: i64) -> Result<(), AppError> {
    match ward_scope(connection, actor)? {
        WardScope::Ward(own) if own != ward_id => Err(forbidden()),
        _ => Ok(()),
    }
}

/// The admission, after proving the actor may reach it.
pub fn ensure_admission(
    connection: &Connection,
    actor: &SessionUser,
    admission_id: i64,
) -> Result<StayRow, AppError> {
    if admission_id <= 0 {
        return Err(AppError::Validation("admissionId must be positive".into()));
    }
    let row = nursing_repo::stay_row(connection, admission_id)?
        .ok_or_else(|| AppError::NotFound(format!("admission {admission_id}")))?;
    ensure_ward(connection, actor, row.ward_id)?;
    Ok(row)
}

/// Writes need a current stay.
pub fn ensure_active(row: &StayRow) -> Result<(), AppError> {
    if row.status == "admitted" {
        Ok(())
    } else {
        Err(AppError::Domain {
            code: "ADMISSION_NOT_ACTIVE",
            message: "This patient is no longer admitted on this bed".into(),
        })
    }
}

/// A bed transfer closes the admission as `transferred` and opens a new one,
/// so one hospital stay is a run of admissions. Vitals and notes are read
/// across the run that contains `admission_id`.
pub fn stay_ids(connection: &Connection, admission_id: i64) -> Result<Vec<i64>, AppError> {
    let all = nursing_repo::patient_stays(connection, admission_id)?;
    let Some(at) = all.iter().position(|row| row.id == admission_id) else {
        return Ok(Vec::new());
    };
    let mut start = at;
    while start > 0 && all[start - 1].status == "transferred" {
        start -= 1;
    }
    let mut end = at;
    while end + 1 < all.len() && all[end].status == "transferred" {
        end += 1;
    }
    Ok(all[start..=end].iter().map(|row| row.id).collect())
}
