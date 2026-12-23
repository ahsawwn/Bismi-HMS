use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Consultation {
    pub id: i64,
    pub visit_id: i64,
    pub doctor_id: i64,
    pub doctor_name: String,
    pub chief_complaints: Option<String>,
    pub examination_notes: Option<String>,
    pub diagnosis: Option<String>,
    pub advice: Option<String>,
    pub follow_up_on: Option<String>,
    /// Warning signs to return to hospital for; printed on the prescription
    /// below the doctor's own advice (migration 066).
    pub red_flags: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveConsultation {
    pub visit_id: i64,
    pub doctor_id: i64,
    pub chief_complaints: Option<String>,
    pub examination_notes: Option<String>,
    pub diagnosis: Option<String>,
    pub advice: Option<String>,
    pub follow_up_on: Option<String>,
    #[serde(default)]
    pub red_flags: Option<String>,
    pub complete: bool,
    /// Lets a role in `vitals.waiver_roles` complete an OPD consult without
    /// vitals; always audited (`vitals.waived`). Ignored unless `complete`.
    #[serde(default)]
    pub vitals_waiver_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabReadiness {
    pub order_id: i64,
    pub test_name: String,
    pub status: String,
    pub refused: bool,
    pub complete: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintReadiness {
    pub visit_id: i64,
    pub ready: bool,
    pub consultation_completed: bool,
    pub blockers: Vec<String>,
    pub lab: Vec<LabReadiness>,
}
