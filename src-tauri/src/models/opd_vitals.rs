//! OPD vitals DTOs: vitals taken by a nurse for an out-patient visit. No money.

use serde::Serialize;

/// One reading on a visit (`patient_vitals.visit_id`). Stamps are UTC.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitVitals {
    pub id: i64,
    pub visit_id: i64,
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
    pub height_cm: Option<f64>,
    pub pain_score: Option<i64>,
    pub notes: Option<String>,
}

/// A row of the nurse's OPD vitals queue: today's out-patient visits.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpdVitalsQueueRow {
    pub visit_id: i64,
    pub patient_id: Option<i64>,
    pub patient_name: String,
    pub patient_age: Option<i64>,
    pub patient_gender: Option<String>,
    pub visit_type: String,
    pub token_label: Option<String>,
    pub doctor_name: Option<String>,
    /// UTC.
    pub created_at: String,
    /// UTC; `None` = no vitals yet.
    pub last_vitals_at: Option<String>,
    pub vitals_count: i64,
}

/// Whether completing an OPD/walk-in-lab consult requires vitals first, and
/// which roles may waive it (`vitals.opd_required` / `vitals.waiver_roles`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpdVitalsRequirement {
    pub opd_required: bool,
    pub waiver_roles: Vec<String>,
}
