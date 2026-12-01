use serde::{Deserialize, Serialize};

pub const PRINT_KINDS: [&str; 5] = [
    "lab_report",
    "prescription",
    "invoice",
    "packet",
    "billing_handoff",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintRequest {
    pub id: i64,
    pub visit_id: i64,
    pub lab_order_id: Option<i64>,
    pub kind: String,
    pub requested_by: String,
    pub status: String,
    pub reason: Option<String>,
    pub created_at: String,
    pub resolved_at: Option<String>,
    pub resolved_by: Option<String>,
    pub printed_at: Option<String>,
    pub patient_name: String,
    pub patient_cnic: Option<String>,
    pub doctor_name: Option<String>,
    pub token_label: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestPrint {
    pub visit_id: i64,
    pub lab_order_id: Option<i64>,
    pub kind: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RejectPrintRequest {
    pub reason: String,
}
