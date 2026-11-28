use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorNotification {
    pub id: i64,
    pub doctor_id: i64,
    pub token_id: Option<i64>,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub read_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDoctorNotification {
    pub doctor_id: i64,
    pub token_id: Option<i64>,
    pub kind: String,
    pub title: String,
    pub body: String,
}
