//! Gynecology / obstetrics records. No money anywhere in this module.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gestation {
    pub weeks: i64,
    pub days: i64,
    /// The EDD the gestation was counted from: the scan EDD when set, else LMP + 280.
    pub effective_edd: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pregnancy {
    pub id: i64,
    pub patient_id: i64,
    pub lmp_date: String,
    pub edd_date: String,
    pub edd_by_scan: Option<String>,
    pub gravida: i64,
    pub para: i64,
    pub abortions: i64,
    pub living: i64,
    pub blood_group: Option<String>,
    pub high_risk: bool,
    pub high_risk_reasons: Vec<String>,
    pub status: String,
    pub status_note: Option<String>,
    pub closed_at: Option<String>,
    pub created_at: String,
    /// "G2 P1 A0 L1".
    pub obstetric_code: String,
    /// Today's gestation; only for an active pregnancy.
    pub gestation: Option<Gestation>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PregnancyInput {
    pub patient_id: i64,
    pub lmp_date: String,
    pub gravida: i64,
    #[serde(default)]
    pub para: i64,
    #[serde(default)]
    pub abortions: i64,
    #[serde(default)]
    pub living: i64,
    #[serde(default)]
    pub blood_group: Option<String>,
    #[serde(default)]
    pub high_risk: bool,
    #[serde(default)]
    pub high_risk_reasons: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePregnancyInput {
    pub lmp_date: String,
    #[serde(default)]
    pub edd_by_scan: Option<String>,
    pub gravida: i64,
    #[serde(default)]
    pub para: i64,
    #[serde(default)]
    pub abortions: i64,
    #[serde(default)]
    pub living: i64,
    #[serde(default)]
    pub blood_group: Option<String>,
    #[serde(default)]
    pub high_risk: bool,
    #[serde(default)]
    pub high_risk_reasons: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClosePregnancyInput {
    /// miscarried | terminated | transferred (delivered comes from record_delivery).
    pub status: String,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AncInput {
    pub fundal_height_cm: Option<i64>,
    pub fetal_heart_rate: Option<i64>,
    pub presentation: Option<String>,
    pub weight_kg: Option<f64>,
    pub bp_systolic: Option<i64>,
    pub bp_diastolic: Option<i64>,
    pub edema: Option<String>,
    pub proteinuria: Option<String>,
    pub hemoglobin: Option<f64>,
    pub fetal_movement: Option<String>,
    pub ultrasound_advised: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AncVisit {
    pub id: i64,
    pub pregnancy_id: i64,
    pub visit_id: i64,
    pub gestation_weeks: Option<i64>,
    pub gestation_days: Option<i64>,
    #[serde(flatten)]
    pub values: AncInput,
    pub created_at: String,
    pub updated_at: String,
    pub doctor_name: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UltrasoundInput {
    pub patient_id: i64,
    pub pregnancy_id: Option<i64>,
    pub visit_id: Option<i64>,
    pub scan_date: Option<String>,
    pub scan_type: String,
    pub referral_reason: Option<String>,
    pub gestational_age_weeks: Option<i64>,
    pub gestational_age_days: Option<i64>,
    pub bpd_mm: Option<f64>,
    pub hc_mm: Option<f64>,
    pub ac_mm: Option<f64>,
    pub fl_mm: Option<f64>,
    pub efw_grams: Option<i64>,
    pub afi_cm: Option<f64>,
    pub fetal_heart_rate: Option<i64>,
    pub placenta_position: Option<String>,
    pub placenta_grade: Option<String>,
    pub fetal_presentation: Option<String>,
    pub number_of_fetuses: Option<i64>,
    pub uterus_size: Option<String>,
    pub ovaries_findings: Option<String>,
    pub free_fluid: bool,
    pub findings: Option<String>,
    pub impression: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UltrasoundReport {
    pub id: i64,
    #[serde(flatten)]
    pub values: UltrasoundInput,
    pub patient_name: String,
    pub performed_by_name: Option<String>,
    pub image_count: usize,
    #[serde(skip)]
    pub image_paths: Vec<String>,
    pub signed_at: Option<String>,
    pub signed_by_name: Option<String>,
    pub reopened_at: Option<String>,
    pub reopen_reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UltrasoundImageInput {
    pub mime: String,
    /// Base64 (a data URL prefix is accepted).
    pub data: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UltrasoundImage {
    pub index: usize,
    pub mime: String,
    pub data: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DeliveryInput {
    pub surgery_id: Option<i64>,
    pub delivery_date: Option<String>,
    pub delivery_type: String,
    pub outcome: String,
    pub baby_weight_grams: Option<i64>,
    pub apgar_1min: Option<i64>,
    pub apgar_5min: Option<i64>,
    pub sex: Option<String>,
    pub complications: Option<String>,
    pub blood_loss_ml: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Delivery {
    pub id: i64,
    pub pregnancy_id: i64,
    #[serde(flatten)]
    pub values: DeliveryInput,
    pub delivered_by_name: Option<String>,
    pub surgery_procedure: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SurgeryRef {
    pub id: i64,
    pub procedure_name: String,
    pub scheduled_date: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PregnancyDetail {
    pub pregnancy: Pregnancy,
    pub anc_visits: Vec<AncVisit>,
    pub ultrasounds: Vec<UltrasoundReport>,
    pub deliveries: Vec<Delivery>,
    /// The patient's surgeries since the LMP, for linking a C-section.
    pub surgeries: Vec<SurgeryRef>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ObstetricRecord {
    pub patient_id: i64,
    pub pregnancies: Vec<PregnancyDetail>,
    /// Pelvic / TV / follicular scans not tied to a pregnancy.
    pub other_ultrasounds: Vec<UltrasoundReport>,
}

/// What the consult screen needs. `enabled` is the specialty gate.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GynecContext {
    pub enabled: bool,
    pub patient_id: Option<i64>,
    pub patient_gender: Option<String>,
    pub active_pregnancy: Option<Pregnancy>,
    pub anc: Option<AncVisit>,
    pub ultrasounds: Vec<UltrasoundReport>,
    pub suggested_complaint: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DrugSafety {
    pub drug_name: String,
    pub matched: Option<String>,
    pub generic_name: Option<String>,
    pub category: Option<String>,
    /// safe | caution | contraindicated | unknown
    pub severity: String,
    pub note: Option<String>,
}

/// One drug row of `common_drugs`.
#[derive(Debug, Clone)]
pub struct CommonDrug {
    pub name: String,
    pub generic_name: Option<String>,
    pub category: Option<String>,
    pub late_category: Option<String>,
    pub note: Option<String>,
}
