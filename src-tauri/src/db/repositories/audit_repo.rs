use rusqlite::{params, Connection, Row};

use crate::errors::AppError;
use crate::models::audit_log::AuditLog;

const COLUMNS: &str =
    "id, event_type, entity, entity_id, summary, actor, created_at";

fn map_row(row: &Row<'_>) -> rusqlite::Result<AuditLog> {
    Ok(AuditLog {
        id: row.get(0)?,
        event_type: row.get(1)?,
        entity: row.get(2)?,
        entity_id: row.get(3)?,
        summary: row.get(4)?,
        actor: row.get(5)?,
        created_at: row.get(6)?,
    })
}

pub fn create(
    connection: &Connection,
    event_type: &str,
    entity: &str,
    entity_id: Option<&str>,
    summary: &str,
    actor: Option<&str>,
) -> Result<AuditLog, AppError> {
    connection.execute(
        "INSERT INTO audit_log (event_type, entity, entity_id, summary, actor) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![event_type, entity, entity_id, summary, actor],
    )?;
    let sql = format!("SELECT {COLUMNS} FROM audit_log WHERE id = ?1");
    connection
        .query_row(&sql, params![connection.last_insert_rowid()], map_row)
        .map_err(AppError::from)
}

pub fn list(connection: &Connection) -> Result<Vec<AuditLog>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM audit_log ORDER BY id DESC LIMIT 500");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
