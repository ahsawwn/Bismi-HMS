use rusqlite::{params, params_from_iter, types::Value, Connection, Row};

use crate::errors::AppError;
use crate::models::audit_log::{AuditFilter, AuditLog};

const COLUMNS: &str = "id, event_type, entity, entity_id, summary, actor, created_at, metadata";

fn map_row(row: &Row<'_>) -> rusqlite::Result<AuditLog> {
    Ok(AuditLog {
        id: row.get(0)?,
        event_type: row.get(1)?,
        entity: row.get(2)?,
        entity_id: row.get(3)?,
        summary: row.get(4)?,
        actor: row.get(5)?,
        created_at: row.get(6)?,
        metadata: row.get(7)?,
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
    create_with_metadata(connection, event_type, entity, entity_id, summary, actor, None)
}

pub fn create_with_metadata(
    connection: &Connection,
    event_type: &str,
    entity: &str,
    entity_id: Option<&str>,
    summary: &str,
    actor: Option<&str>,
    metadata: Option<&str>,
) -> Result<AuditLog, AppError> {
    connection.execute(
        "INSERT INTO audit_log (event_type, entity, entity_id, summary, actor, metadata) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![event_type, entity, entity_id, summary, actor, metadata],
    )?;
    let sql = format!("SELECT {COLUMNS} FROM audit_log WHERE id = ?1");
    connection
        .query_row(&sql, params![connection.last_insert_rowid()], map_row)
        .map_err(AppError::from)
}

/// Newest-first rows for a fixed set of event types (role-capability change
/// feed). `event_types` is a small hardcoded slice from the service layer,
/// never caller text, so it is safe to inline as `?` placeholders.
pub fn list_by_event_types(
    connection: &Connection,
    event_types: &[&str],
    limit: i64,
) -> Result<Vec<AuditLog>, AppError> {
    let placeholders = event_types.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
    let sql = format!(
        "SELECT {COLUMNS} FROM audit_log WHERE event_type IN ({placeholders}) \
         ORDER BY id DESC LIMIT ?"
    );
    let mut values: Vec<Value> = event_types
        .iter()
        .map(|event| Value::Text((*event).to_owned()))
        .collect();
    values.push(Value::Integer(limit));
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(values), map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list(connection: &Connection) -> Result<Vec<AuditLog>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM audit_log ORDER BY id DESC LIMIT 500");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Every predicate is a fixed SQL fragment with a bound value; no caller text
/// is concatenated into the statement.
pub fn search(connection: &Connection, filter: &AuditFilter) -> Result<Vec<AuditLog>, AppError> {
    let mut sql = format!("SELECT {COLUMNS} FROM audit_log WHERE 1 = 1");
    let mut values: Vec<Value> = Vec::new();

    if let Some(actor) = filter.actor.as_deref() {
        sql.push_str(" AND actor = ?");
        values.push(Value::Text(actor.to_owned()));
    }
    if let Some(event_type) = filter.event_type.as_deref() {
        sql.push_str(" AND event_type = ?");
        values.push(Value::Text(event_type.to_owned()));
    }
    if let Some(entity) = filter.entity.as_deref() {
        sql.push_str(" AND entity = ?");
        values.push(Value::Text(entity.to_owned()));
    }
    if let Some(query) = filter.query.as_deref() {
        sql.push_str(" AND (summary LIKE ? OR entity_id LIKE ?)");
        let pattern = format!("%{query}%");
        values.push(Value::Text(pattern.clone()));
        values.push(Value::Text(pattern));
    }
    if let Some(date_from) = filter.date_from.as_deref() {
        sql.push_str(" AND substr(created_at, 1, 10) >= ?");
        values.push(Value::Text(date_from.to_owned()));
    }
    if let Some(date_to) = filter.date_to.as_deref() {
        sql.push_str(" AND substr(created_at, 1, 10) <= ?");
        values.push(Value::Text(date_to.to_owned()));
    }
    sql.push_str(" ORDER BY id DESC LIMIT ?");
    values.push(Value::Integer(filter.limit.unwrap_or(500)));

    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(values), map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
