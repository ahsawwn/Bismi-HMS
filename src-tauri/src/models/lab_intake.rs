use serde::{Deserialize, Serialize};

use crate::models::patient::CreatePatient;

/// A lab-led walk-in: patient details, chosen tests and the reception handoff.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewLabIntake {
    pub patient: CreatePatient,
    /// "Yes, same person" to the shared-phone question: use this record.
    #[serde(default)]
    pub existing_patient_id: Option<i64>,
    /// "No, different person": register despite the shared phone.
    #[serde(default)]
    pub allow_shared_phone: bool,
    #[serde(default)]
    pub test_ids: Vec<i64>,
    #[serde(default)]
    pub profile_ids: Vec<i64>,
    pub notes: Option<String>,
}

/// Deliberately money-free: lab staff only receive the ids they need to work.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabIntakeResult {
    pub patient_id: i64,
    pub visit_id: i64,
    pub lab_order_id: i64,
    pub handoff_id: i64,
    /// "Today, 6:30 PM": when results are ready, timed from registration.
    pub reporting_time: String,
    /// Host local `YYYY-MM-DD HH:MM:SS`.
    pub reporting_at: String,
}
