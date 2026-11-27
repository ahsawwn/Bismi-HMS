use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Visit {
    pub id: i64,
    pub shift_id: i64,
    pub patient_id: Option<i64>,
    pub patient_name: String,
    pub patient_phone: Option<String>,
    pub patient_age: Option<i64>,
    pub patient_gender: Option<String>,
    pub doctor_id: Option<i64>,
    pub doctor_name: Option<String>,
    pub status: String,
    pub invoice_number: Option<String>,
    pub invoice_generated_at: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub total_paise: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitCharge {
    pub id: i64,
    pub visit_id: i64,
    pub category: String,
    pub description: String,
    pub amount_paise: i64,
    pub paid_method: Option<String>,
    pub created_at: String,
    pub voided_at: Option<String>,
    pub voided_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitDetail {
    #[serde(flatten)]
    pub visit: Visit,
    pub charges: Vec<VisitCharge>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateVisit {
    pub shift_id: i64,
    pub patient_id: i64,
    pub doctor_id: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetVisitStatus {
    pub status: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateVisitCharge {
    pub visit_id: i64,
    pub category: String,
    pub description: String,
    pub amount_paise: i64,
    pub paid_method: Option<String>,
}
