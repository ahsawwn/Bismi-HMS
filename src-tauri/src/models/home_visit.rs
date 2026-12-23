//! Reception's "Schedule Home Visit" dialog — a dedicated path to a
//! `visit_type = 'home_visit'` row, separate from the `NewVisitDialog`
//! toggle. Doctor and nurse are each optional; at least one is required.

use serde::{Deserialize, Serialize};

use crate::models::patient::DeskPatient;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleHomeVisit {
    #[serde(default)]
    pub patient_id: Option<i64>,
    #[serde(default)]
    pub new_patient: Option<DeskPatient>,
    #[serde(default)]
    pub doctor_id: Option<i64>,
    #[serde(default)]
    pub nurse_staff_id: Option<i64>,
    pub address: String,
    /// Host local `YYYY-MM-DD HH:MM:SS`, combined by the client from its date
    /// + time fields.
    pub scheduled_at: String,
    pub charge_paise: i64,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleHomeVisitResult {
    pub visit_id: i64,
    pub patient_name: String,
    pub doctor_task_id: Option<i64>,
    pub nurse_task_id: Option<i64>,
}

/// Settings → Hospital defaults the dialog pre-fills, never a floor or ceiling.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeVisitDefaults {
    pub default_charge_paise: i64,
    pub default_duration_minutes: i64,
}
