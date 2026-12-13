use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IvRecordingAdditive {
    pub id: i64,
    pub additive_id: Option<i64>,
    pub name: String,
    pub dose: Option<String>,
}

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
    pub fluid_id: Option<i64>,
    pub volume_ml: Option<i64>,
    pub rate_ml_hr: Option<i64>,
    pub started_at: Option<String>,
    pub paused_at: Option<String>,
    pub pause_reason: Option<String>,
    pub completed_at: Option<String>,
    pub additives: Vec<IvRecordingAdditive>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IvAdditiveInput {
    pub additive_id: Option<i64>,
    pub name: String,
    pub dose: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateIvRecording {
    pub visit_id: i64,
    pub medicine_name: String,
    pub dosage: Option<String>,
    pub frequency: Option<String>,
    pub reason: Option<String>,
    pub fluid_id: Option<i64>,
    pub volume_ml: Option<i64>,
    pub rate_ml_hr: Option<i64>,
    #[serde(default)]
    pub additives: Vec<IvAdditiveInput>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertIvToIpd {
    pub visit_id: i64,
    pub bed_id: i64,
    pub notes: Option<String>,
}

/// IV fluid catalog entry: defaults and price for the doctor's picker.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IvFluid {
    pub id: i64,
    pub name: String,
    pub short_name: String,
    pub default_volume_ml: Option<i64>,
    pub default_rate_ml_hr: Option<i64>,
    pub price_paise: i64,
    pub common_additive_ids: Vec<i64>,
    pub active: bool,
}

/// IV additive catalog entry: default dose and price for the doctor's picker.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IvAdditive {
    pub id: i64,
    pub name: String,
    pub short_name: String,
    pub default_dose: Option<String>,
    pub price_paise: i64,
    pub active: bool,
}

/// One IV order on a ward or a doctor's patients, with enough bed/admission
/// context for the nurse's and doctor's mobile IV lists (never money).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WardIvOrder {
    #[serde(flatten)]
    pub order: IvRecording,
    pub ward_id: i64,
    pub ward_name: String,
    pub bed_label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IvNote {
    pub id: i64,
    pub iv_recording_id: i64,
    pub note: String,
    pub created_at: String,
    pub created_by_name: String,
}
