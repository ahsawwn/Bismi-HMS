use serde::{Deserialize, Serialize};

use crate::models::patient::CreatePatient;

/// A referral order: `lab_only` tests sent out to the external lab (IDC).
/// One of `visit_id` (today's lab queue), `patient_id` (search) or `patient`
/// (register now, like lab intake) names who it is for.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateReferral {
    #[serde(default)]
    pub visit_id: Option<i64>,
    #[serde(default)]
    pub patient_id: Option<i64>,
    #[serde(default)]
    pub patient: Option<CreatePatient>,
    /// "Yes, same person" to the shared-phone question.
    #[serde(default)]
    pub existing_patient_id: Option<i64>,
    #[serde(default)]
    pub allow_shared_phone: bool,
    pub test_ids: Vec<i64>,
    #[serde(default)]
    pub sample_collected: bool,
    #[serde(default)]
    pub notes: Option<String>,
}

/// What the lab sees after ordering: no prices (the amount is only inside the
/// WhatsApp text the server builds for the external lab).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferralResult {
    pub lab_order_id: i64,
    pub visit_id: i64,
    pub patient_id: i64,
    pub patient_name: String,
    pub test_names: Vec<String>,
    pub share: ReferralShare,
}

/// A ready `wa.me` link. `enabled` is false (with `reason`) while WhatsApp is
/// off or the IDC number is blank; the client disables its button then.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferralShare {
    pub enabled: bool,
    pub reason: Option<String>,
    pub idc_name: String,
    pub url: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WhatsappSettings {
    pub enabled: bool,
    /// Digits only, country code first: 92XXXXXXXXXX.
    pub idc_number: String,
    pub idc_name: String,
}

/// A patient the lab can refer (search result).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferralPatient {
    pub id: i64,
    pub name: String,
    pub cnic: Option<String>,
    pub phone: Option<String>,
}
