use std::path::Path;

use rusqlite::Connection;

use crate::db::{self, repositories::audit_repo};
use crate::errors::AppError;

pub fn record(
    db_path: &Path,
    event_type: &str,
    entity: &str,
    entity_id: Option<&str>,
    summary: &str,
    actor: Option<&str>,
) -> Result<(), AppError> {
    record_in(
        &db::open(db_path)?,
        event_type,
        entity,
        entity_id,
        summary,
        actor,
    )
}

pub fn list(db_path: &Path) -> Result<Vec<crate::models::audit_log::AuditLog>, AppError> {
    audit_repo::list(&db::open(db_path)?)
}

pub fn record_in(
    connection: &Connection,
    event_type: &str,
    entity: &str,
    entity_id: Option<&str>,
    summary: &str,
    actor: Option<&str>,
) -> Result<(), AppError> {
    audit_repo::create(
        connection,
        event_type,
        entity,
        entity_id,
        summary,
        actor,
    )?;
    Ok(())
}
