use serde::{Deserialize, Serialize};

use crate::models::payment::method_label;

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
    /// Current CNIC of the linked patient, shown beside the name.
    pub patient_cnic: Option<String>,
    /// `opd`, `ipd`, `walkin_lab` or `emergency`.
    pub visit_type: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitCharge {
    pub id: i64,
    pub visit_id: i64,
    pub category: String,
    pub description: String,
    pub amount_paise: i64,
    pub created_at: String,
    pub voided_at: Option<String>,
    pub voided_reason: Option<String>,
    // Computed from the payments ledger on every read; never stored.
    pub paid_paise: i64,
    pub balance_paise: i64,
    pub status: &'static str,
    /// Methods with money still on this charge, e.g. `["cash", "card"]`.
    pub methods: Vec<String>,
}

impl VisitCharge {
    /// "Cash", "Cash + Card", or "—" while nothing is paid.
    pub fn payment_label(&self) -> String {
        if self.methods.is_empty() {
            return "—".into();
        }
        self.methods
            .iter()
            .map(|method| method_label(method))
            .collect::<Vec<_>>()
            .join(" + ")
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
    /// Method of a full payment taken together with the charge. `None` or
    /// "unpaid" adds the charge only; part payments go through the ledger.
    pub paid_method: Option<String>,
    #[serde(default)]
    pub paid_reference: Option<String>,
}
