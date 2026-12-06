use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IvRecording {
    pub id: i64,
    pub visit_id: i64,
    pub patient_id: Option<i64>,
    pub patient_name: String,
    pub doctor_id: i64,
    pub doctor_name: String,
    pub medicine_name: String,
    pub dosage: Option<String>,
    pub frequency: Option<String>,
    pub reason: Option<String>,
    pub admission_id: Option<i64>,
    pub created_by: String,
    pub created_at: String,
    /// ordered → running → completed (set by the ward nurse), or cancelled.
    pub status: String,
    pub status_updated_at: Option<String>,
    pub status_updated_by: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateIvRecording {
    pub visit_id: i64,
    pub medicine_name: String,
    pub dosage: Option<String>,
    pub frequency: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertIvToIpd {
    pub visit_id: i64,
    pub bed_id: i64,
    pub notes: Option<String>,
}
