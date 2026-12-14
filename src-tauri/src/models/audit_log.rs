use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditLog {
    pub id: i64,
    pub event_type: String,
    pub entity: String,
    pub entity_id: Option<String>,
    pub summary: String,
    pub actor: Option<String>,
    pub created_at: String,
    /// Raw JSON, when the event carries structured detail (e.g. a role
    /// capability change). `None` for every older/plain event.
    pub metadata: Option<String>,
}

/// Server-side filters for the audit viewer. Every field is optional so the
/// screen can start from the unfiltered recent-event list.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditFilter {
    pub actor: Option<String>,
    pub event_type: Option<String>,
    pub entity: Option<String>,
    pub query: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub limit: Option<i64>,
}
