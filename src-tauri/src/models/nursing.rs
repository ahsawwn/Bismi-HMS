//! Ward nursing DTOs. None of these carry a billing amount: nurses never see money.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NurseWard {
    pub id: i64,
    pub name: String,
    pub ward_type: String,
    pub floor: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WardBed {
    pub bed_id: i64,
    pub bed_number: String,
    pub status: String,
    pub admission_id: Option<i64>,
    pub patient_name: Option<String>,
    pub last_vitals_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WardAdmission {
    pub admission_id: i64,
    pub patient_id: i64,
    pub patient_name: String,
    pub gender: Option<String>,
    pub age_years: Option<i64>,
    pub ward_id: i64,
    pub ward_name: String,
    pub bed_id: i64,
    pub bed_number: String,
    pub doctor_name: Option<String>,
    pub admitted_on: String,
    pub last_vitals_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdmissionDetail {
    pub admission_id: i64,
    pub status: String,
    pub admitted_on: String,
    pub discharged_on: Option<String>,
    pub ward_id: i64,
    pub ward_name: String,
    pub bed_id: i64,
    pub bed_number: String,
    pub patient_id: i64,
    pub patient_name: String,
    pub gender: Option<String>,
    pub date_of_birth: Option<String>,
    pub age_years: Option<i64>,
    pub blood_group: Option<String>,
    pub allergies: Option<String>,
    pub chronic_conditions: Option<String>,
    pub doctor_id: Option<i64>,
    pub doctor_name: Option<String>,
    /// The active login linked to the admitting doctor, for "Call Doctor".
    pub doctor_user_id: Option<i64>,
    pub visit_id: Option<i64>,
    pub last_vitals_at: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VitalsInput {
    pub temperature_c: Option<f64>,
    pub pulse_bpm: Option<i64>,
    pub bp_systolic: Option<i64>,
    pub bp_diastolic: Option<i64>,
    pub spo2: Option<i64>,
    pub respiratory_rate: Option<i64>,
    pub blood_sugar_mgdl: Option<i64>,
    pub weight_kg: Option<f64>,
    /// OPD only (`opd_vitals_repo`); admission vitals do not store it.
    pub height_cm: Option<f64>,
    pub pain_score: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Vitals {
    pub id: i64,
    pub admission_id: i64,
    /// UTC, `YYYY-MM-DD HH:MM:SS`.
    pub recorded_at: String,
    pub recorded_by: i64,
    pub recorded_by_name: String,
    pub temperature_c: Option<f64>,
    pub pulse_bpm: Option<i64>,
    pub bp_systolic: Option<i64>,
    pub bp_diastolic: Option<i64>,
    pub spo2: Option<i64>,
    pub respiratory_rate: Option<i64>,
    pub blood_sugar_mgdl: Option<i64>,
    pub weight_kg: Option<f64>,
    pub pain_score: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdmissionNote {
    pub id: i64,
    pub admission_id: i64,
    pub note: String,
    /// UTC, `YYYY-MM-DD HH:MM:SS`.
    pub created_at: String,
    pub created_by: i64,
    pub created_by_name: String,
    pub created_by_role: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderedMedicine {
    pub medicine_name: String,
    pub dosage: Option<String>,
    pub frequency: Option<String>,
    pub duration_days: Option<i64>,
    pub instructions: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionSummary {
    pub id: i64,
    pub doctor_name: Option<String>,
    pub diagnosis: Option<String>,
    pub advice: Option<String>,
    pub created_at: String,
    pub items: Vec<OrderedMedicine>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingLabOrder {
    pub id: i64,
    pub status: String,
    pub ordered_at: String,
    pub tests: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdmissionOrders {
    pub iv_orders: Vec<crate::models::iv::IvRecording>,
    pub prescriptions: Vec<PrescriptionSummary>,
    pub pending_lab_orders: Vec<PendingLabOrder>,
}
