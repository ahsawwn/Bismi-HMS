use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Prescription {
    pub id: i64,
    pub visit_id: i64,
    pub doctor_id: Option<i64>,
    pub doctor_name: Option<String>,
    pub complaints: Option<String>,
    pub diagnosis: Option<String>,
    pub advice: Option<String>,
    pub follow_up_on: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionItem {
    pub id: i64,
    pub prescription_id: i64,
    pub medicine_name: String,
    pub dosage: Option<String>,
    pub frequency: Option<String>,
    pub duration_days: Option<i64>,
    pub instructions: Option<String>,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionDetail {
    #[serde(flatten)]
    pub prescription: Prescription,
    pub items: Vec<PrescriptionItem>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionItemInput {
    pub medicine_name: String,
    pub dosage: Option<String>,
    pub frequency: Option<String>,
    pub duration_days: Option<i64>,
    pub instructions: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePrescription {
    pub visit_id: i64,
    pub doctor_id: Option<i64>,
    pub complaints: Option<String>,
    pub diagnosis: Option<String>,
    pub advice: Option<String>,
    pub follow_up_on: Option<String>,
    pub items: Vec<PrescriptionItemInput>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePrescription {
    pub doctor_id: Option<i64>,
    pub complaints: Option<String>,
    pub diagnosis: Option<String>,
    pub advice: Option<String>,
    pub follow_up_on: Option<String>,
    pub items: Vec<PrescriptionItemInput>,
}
