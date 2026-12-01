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

impl VisitCharge {
    /// A charge with no payment method has not been paid.
    pub fn is_unpaid(&self) -> bool {
        self.paid_method
            .as_deref()
            .is_none_or(|method| method == "unpaid")
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitDetail {
    #[serde(flatten)]
    pub visit: Visit,
    pub charges: Vec<VisitCharge>,
}

/// Doctor-facing view: no invoice identifiers, totals, or charge rows ever
/// leave the service for clinical roles. The frontend schema treats those
/// billing fields as optional because they are absent from this payload.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalVisit {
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
    pub notes: Option<String>,
    pub created_at: String,
}

impl From<Visit> for ClinicalVisit {
    fn from(visit: Visit) -> Self {
        Self {
            id: visit.id,
            shift_id: visit.shift_id,
            patient_id: visit.patient_id,
            patient_name: visit.patient_name,
            patient_phone: visit.patient_phone,
            patient_age: visit.patient_age,
            patient_gender: visit.patient_gender,
            doctor_id: visit.doctor_id,
            doctor_name: visit.doctor_name,
            status: visit.status,
            notes: visit.notes,
            created_at: visit.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalVisitDetail {
    #[serde(flatten)]
    pub visit: ClinicalVisit,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum VisitListResponse {
    Full(Vec<Visit>),
    Clinical(Vec<ClinicalVisit>),
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum VisitDetailResponse {
    Full(VisitDetail),
    Clinical(ClinicalVisitDetail),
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
