//! Nurse duty DTOs. No money anywhere here.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NurseDutyStatus {
    /// `on`, `paused` or `off` — `on` while an active home visit overrides a
    /// stored `paused`/`off` (see `on_home_visit`).
    pub status: String,
    pub reason: Option<String>,
    pub on_home_visit: bool,
    pub changed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NurseOption {
    pub user_id: i64,
    pub staff_id: Option<i64>,
    pub name: String,
}

/// A home visit assigned to the nurse, not yet completed — the banner on
/// their home screen. No money.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NurseHomeVisit {
    pub visit_id: i64,
    pub patient_name: String,
    pub scheduled_at: Option<String>,
    pub started_at: Option<String>,
    pub address: Option<String>,
}
