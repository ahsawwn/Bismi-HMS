use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabTest {
    pub id: i64,
    pub name: String,
    pub category: Option<String>,
    pub sample_type: Option<String>,
    pub price_paise: i64,
    pub reference_range: Option<String>,
    pub unit: Option<String>,
    pub active: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateLabTest {
    pub name: String,
    pub category: Option<String>,
    pub sample_type: Option<String>,
    pub price_paise: i64,
    pub reference_range: Option<String>,
    pub unit: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateLabTest {
    pub name: String,
    pub category: Option<String>,
    pub sample_type: Option<String>,
    pub price_paise: i64,
    pub reference_range: Option<String>,
    pub unit: Option<String>,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabOrderItem {
    pub id: i64,
    pub lab_order_id: i64,
    pub lab_test_id: i64,
    pub test_name: String,
    pub price_paise: i64,
    pub result_value: Option<String>,
    pub result_notes: Option<String>,
    pub completed_at: Option<String>,
    pub refused_at: Option<String>,
    pub refused_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabOrder {
    pub id: i64,
    pub visit_id: i64,
    pub patient_id: Option<i64>,
    pub patient_name: Option<String>,
    pub status: String,
    pub ordered_at: String,
    pub completed_at: Option<String>,
    pub notes: Option<String>,
    pub items: Vec<LabOrderItem>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabOrderSummary {
    pub id: i64,
    pub visit_id: i64,
    pub patient_id: Option<i64>,
    pub patient_name: Option<String>,
    pub status: String,
    pub ordered_at: String,
    pub completed_at: Option<String>,
    pub test_count: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateLabOrder {
    pub visit_id: i64,
    pub test_ids: Vec<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetLabOrderStatus {
    pub status: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordLabResult {
    pub result_value: Option<String>,
    pub result_notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefuseLabItem {
    pub reason: String,
}
