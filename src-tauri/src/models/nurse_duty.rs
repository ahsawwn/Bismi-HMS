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

/// The doctor's or nurse's own "Home Visit" screen — read by whichever of
/// them is assigned to it (or admin). No money: a home visit charge is
/// desk-only.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeVisitDetail {
    pub visit_id: i64,
    pub patient_name: String,
    pub status: String,
    pub address: Option<String>,
    pub scheduled_at: Option<String>,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
    pub duration_minutes: Option<i64>,
    pub notes: Option<String>,
    pub doctor_id: Option<i64>,
    pub doctor_name: Option<String>,
    pub nurse_staff_id: Option<i64>,
    pub nurse_name: Option<String>,
}
