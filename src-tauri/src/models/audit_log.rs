use serde::Serialize;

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
}
