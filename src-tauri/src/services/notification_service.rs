use std::path::Path;

use crate::db::{self, repositories::notification_repo};
use crate::errors::AppError;
use crate::models::notification::DoctorNotification;
use crate::models::user::SessionUser;

/// Doctors only ever read their own handoff feed; administrators may audit any.
pub fn list_for(db_path: &Path, actor: &SessionUser) -> Result<Vec<DoctorNotification>, AppError> {
    let doctor_id = require_doctor(actor)?;
    notification_repo::list_for_doctor(&db::open(db_path)?, doctor_id)
}

pub fn mark_read(db_path: &Path, actor: &SessionUser, id: i64) -> Result<bool, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let doctor_id = require_doctor(actor)?;
    notification_repo::mark_read(&db::open(db_path)?, id, doctor_id)
}

fn require_doctor(actor: &SessionUser) -> Result<i64, AppError> {
    if actor.role == crate::models::user::Role::Admin {
        return actor.doctor_id.ok_or_else(|| {
            AppError::Domain {
                code: "FORBIDDEN",
                message: "Link an administrator to a doctor profile to read notifications".into(),
            }
        });
    }
    actor.doctor_id.ok_or_else(|| AppError::Domain {
        code: "FORBIDDEN",
        message: "Link this account to a doctor profile to read notifications".into(),
    })
}
