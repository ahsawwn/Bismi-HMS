//! Who may reach a visit's blood records. Nurses: only a visit admitted in
//! their ward. Doctors: `doctor_scope` (reads follow `read_scope`, writes their
//! own visits). Everyone else with the command's capability is unscoped.

use rusqlite::Connection;

use super::domain;
use crate::db::repositories::cross_match_repo;
use crate::errors::AppError;
use crate::models::user::{Role, SessionUser};
use crate::services::doctor_scope;
use crate::services::nursing_service::{ward_scope, WardScope};

fn ensure_ward(connection: &Connection, actor: &SessionUser, visit_id: i64) -> Result<(), AppError> {
    if actor.role != Role::Nurse {
        return Ok(());
    }
    match ward_scope(connection, actor)? {
        WardScope::All => Ok(()),
        WardScope::Ward(ward) => {
            if cross_match_repo::active_ward_for_visit(connection, visit_id)? == Some(ward) {
                Ok(())
            } else {
                Err(domain("FORBIDDEN", "This patient is not admitted in your ward"))
            }
        }
    }
}

pub fn ensure_visit_read(connection: &Connection, actor: &SessionUser, visit_id: i64) -> Result<(), AppError> {
    ensure_ward(connection, actor, visit_id)?;
    doctor_scope::ensure_visit_read(connection, actor, visit_id)
}

pub fn ensure_visit_write(connection: &Connection, actor: &SessionUser, visit_id: i64) -> Result<(), AppError> {
    ensure_ward(connection, actor, visit_id)?;
    doctor_scope::ensure_visit_access(connection, actor, visit_id)
}
