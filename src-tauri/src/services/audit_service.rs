use std::path::Path;

use chrono::NaiveDate;
use rusqlite::Connection;

use crate::db::{self, repositories::audit_repo};
use crate::errors::AppError;
use crate::models::audit_log::{AuditFilter, AuditLog};

/// Canonical event name for invoice issuance across services, seeds and filters.
pub const INVOICE_ISSUE: &str = "invoice.issue";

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

pub fn list(db_path: &Path) -> Result<Vec<AuditLog>, AppError> {
    audit_repo::list(&db::open(db_path)?)
}

pub fn search(db_path: &Path, filter: AuditFilter) -> Result<Vec<AuditLog>, AppError> {
    audit_repo::search(&db::open(db_path)?, &normalize(filter)?)
}

pub fn record_in(
    connection: &Connection,
    event_type: &str,
    entity: &str,
    entity_id: Option<&str>,
    summary: &str,
    actor: Option<&str>,
) -> Result<(), AppError> {
    audit_repo::create(connection, event_type, entity, entity_id, summary, actor)?;
    Ok(())
}

/// Same as `record_in`, plus a JSON `metadata` blob (e.g. a role-capability
/// change: `{capability, roleCode, affectedUserCount, wasCritical}`).
pub fn record_in_meta(
    connection: &Connection,
    event_type: &str,
    entity: &str,
    entity_id: Option<&str>,
    summary: &str,
    actor: Option<&str>,
    metadata: &serde_json::Value,
) -> Result<(), AppError> {
    audit_repo::create_with_metadata(
        connection,
        event_type,
        entity,
        entity_id,
        summary,
        actor,
        Some(&metadata.to_string()),
    )?;
    Ok(())
}

fn normalize(mut filter: AuditFilter) -> Result<AuditFilter, AppError> {
    filter.actor = clean(filter.actor, 100, "actor")?;
    filter.event_type = clean(filter.event_type, 100, "eventType")?;
    filter.entity = clean(filter.entity, 100, "entity")?;
    filter.query = clean(filter.query, 200, "query")?;
    filter.date_from = validate_date(filter.date_from, "dateFrom")?;
    filter.date_to = validate_date(filter.date_to, "dateTo")?;
    if let (Some(from), Some(to)) = (filter.date_from.as_deref(), filter.date_to.as_deref()) {
        if from > to {
            return Err(AppError::Validation(
                "dateFrom must not be later than dateTo".into(),
            ));
        }
    }
    filter.limit = Some(filter.limit.unwrap_or(500).clamp(1, 1_000));
    Ok(filter)
}

fn clean(value: Option<String>, max: usize, label: &str) -> Result<Option<String>, AppError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.len() > max {
        return Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )));
    }
    Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()))
}

fn validate_date(value: Option<String>, label: &str) -> Result<Option<String>, AppError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").is_err() {
        return Err(AppError::Validation(format!("{label} must be YYYY-MM-DD")));
    }
    Ok(Some(trimmed.to_owned()))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-audit-test-{nanos}.db"))
    }

    fn seed(db_path: &Path) {
        let connection = db::open(db_path).expect("open");
        connection
            .execute_batch(
                "INSERT INTO audit_log (event_type, entity, entity_id, summary, actor, created_at) \
                 VALUES ('settings.updated', 'settings', 'invoice.prefix', 'Prefix changed', 'owner', '2026-11-01 09:00:00'), \
                        ('invoice.issue', 'invoice', '7', 'Invoice issued', 'owner', '2026-11-20 10:00:00'), \
                        ('token.cancelled', 'visit_token', '8', 'Patient left', 'reception', '2026-11-28 11:00:00');",
            )
            .expect("seed audit");
    }

    #[test]
    fn search_filters_by_actor_event_entity_date_and_text() {
        let db_path = path();
        db::run_migrations(&db_path).expect("migrations");
        seed(&db_path);

        let actor = search(
            &db_path,
            AuditFilter {
                actor: Some(" reception ".into()),
                ..AuditFilter::default()
            },
        )
        .expect("actor search");
        assert_eq!(actor.len(), 1);
        assert_eq!(actor[0].event_type, "token.cancelled");

        let date = search(
            &db_path,
            AuditFilter {
                date_from: Some("2026-11-20".into()),
                date_to: Some("2026-11-28".into()),
                ..AuditFilter::default()
            },
        )
        .expect("date search");
        assert_eq!(date.len(), 2);

        let text = search(
            &db_path,
            AuditFilter {
                query: Some("prefix".into()),
                ..AuditFilter::default()
            },
        )
        .expect("text search");
        assert_eq!(text.len(), 1);
        assert_eq!(text[0].entity_id.as_deref(), Some("invoice.prefix"));

        let invoice = search(
            &db_path,
            AuditFilter {
                event_type: Some(INVOICE_ISSUE.into()),
                ..AuditFilter::default()
            },
        )
        .expect("invoice event search");
        assert_eq!(invoice.len(), 1);
        assert_eq!(invoice[0].event_type, INVOICE_ISSUE);

        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn search_rejects_invalid_dates_and_clamps_limit() {
        let db_path = path();
        db::run_migrations(&db_path).expect("migrations");
        seed(&db_path);

        assert!(search(
            &db_path,
            AuditFilter {
                date_from: Some("28-11-2026".into()),
                ..AuditFilter::default()
            },
        )
        .is_err());

        let many = search(
            &db_path,
            AuditFilter {
                limit: Some(9_999),
                ..AuditFilter::default()
            },
        )
        .expect("clamped search");
        assert_eq!(many.len(), 3);

        std::fs::remove_file(db_path).ok();
    }
}
