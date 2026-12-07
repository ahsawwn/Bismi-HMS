//! Operation theatre DTOs. Charges and consumable prices are money: they are
//! `None` for every role without desk or finance access (doctor, nurse).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::models::bloodbank::BloodRequest;
use crate::models::visit::VisitCharge;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OtRoom {
    pub id: i64,
    pub name: String,
    pub room_type: String,
    pub active: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OtRoomInput {
    pub name: String,
    pub room_type: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Surgery {
    pub id: i64,
    pub visit_id: i64,
    pub admission_id: Option<i64>,
    pub patient_id: Option<i64>,
    pub patient_name: String,
    pub token_label: Option<String>,
    pub ward_bed: Option<String>,
    pub ot_room_id: i64,
    pub ot_room_name: String,
    pub scheduled_date: String,
    pub scheduled_start: Option<String>,
    pub scheduled_duration_minutes: i64,
    pub primary_surgeon_id: i64,
    pub primary_surgeon_name: String,
    pub assistant_surgeon_id: Option<i64>,
    pub assistant_surgeon_name: Option<String>,
    pub anesthetist_id: Option<i64>,
    pub anesthetist_name: Option<String>,
    pub scrub_nurse_id: Option<i64>,
    pub scrub_nurse_name: Option<String>,
    pub circulating_nurse_id: Option<i64>,
    pub circulating_nurse_name: Option<String>,
    pub procedure_name: String,
    pub diagnosis: Option<String>,
    pub anesthesia_type: Option<String>,
    pub status: String,
    pub scheduled_by_name: Option<String>,
    pub scheduled_at: String,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
    pub actual_duration_minutes: Option<i64>,
    pub pre_op_notes: Option<String>,
    pub fitness_status: Option<String>,
    pub consent_confirmed: bool,
    pub has_consent_scan: bool,
    pub intra_op_findings: Option<String>,
    pub procedure_performed: Option<String>,
    pub complications: Option<String>,
    pub estimated_blood_loss_ml: Option<i64>,
    pub post_op_plan: Option<String>,
    pub post_op_diet: Option<String>,
    pub post_op_mobility: Option<String>,
    pub post_op_drains: Option<String>,
    pub post_op_follow_up: Option<String>,
    pub surgeon_signature_at: Option<String>,
    pub surgeon_signature_by_name: Option<String>,
    pub ot_charge_paise: Option<i64>,
    pub surgery_charge_paise: Option<i64>,
    pub anesthesia_charge_paise: Option<i64>,
    pub notes: Option<String>,
    pub status_reason: Option<String>,
    pub status_changed_at: Option<String>,
    pub postpone_count: i64,
    pub signin_done: bool,
    pub timeout_done: bool,
    pub signout_done: bool,
    /// Linked blood requests still waiting for the lab (pending/matched).
    pub pending_blood_requests: i64,
    /// The primary surgeon's login, for "Sign" (only that user may sign).
    pub primary_surgeon_user_id: Option<i64>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Checklist {
    pub signin_patient_identity_confirmed: bool,
    pub signin_site_confirmed: bool,
    pub signin_consent_signed: bool,
    pub signin_allergies_checked: bool,
    pub signin_difficult_airway_risk: bool,
    pub signin_blood_loss_risk: bool,
    pub signin_completed_at: Option<String>,
    pub signin_completed_by_name: Option<String>,
    pub signin_override_reason: Option<String>,
    pub timeout_team_introductions: bool,
    pub timeout_patient_name_confirmed: bool,
    pub timeout_procedure_confirmed: bool,
    pub timeout_critical_events_reviewed: bool,
    pub timeout_imaging_displayed: bool,
    pub timeout_antibiotic_given: bool,
    pub timeout_completed_at: Option<String>,
    pub timeout_completed_by_name: Option<String>,
    pub timeout_override_reason: Option<String>,
    pub signout_procedure_named: bool,
    pub signout_instrument_count_correct: bool,
    pub signout_specimen_labeled: bool,
    pub signout_equipment_issues: bool,
    pub signout_recovery_plan_reviewed: bool,
    pub signout_completed_at: Option<String>,
    pub signout_completed_by_name: Option<String>,
    pub signout_override_reason: Option<String>,
    pub notes: Option<String>,
}

/// One phase's ticks. Item keys are the column names without the phase
/// prefix (`patient_identity_confirmed`, `antibiotic_given`, …).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChecklistPhaseInput {
    #[serde(default)]
    pub items: BTreeMap<String, bool>,
    /// Stamp the phase completed (every item ticked, or an override reason).
    #[serde(default)]
    pub complete: bool,
    /// Emergency: complete without every tick. Audited; doctors and admin only.
    pub override_reason: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Consumable {
    pub id: i64,
    pub surgery_id: i64,
    pub name: String,
    pub quantity: i64,
    pub unit_price_paise: Option<i64>,
    pub total_paise: Option<i64>,
    pub is_implant: bool,
    pub lot_number: Option<String>,
    pub notes: Option<String>,
    pub charged: bool,
    pub added_by_name: Option<String>,
    pub added_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsumableInput {
    pub name: String,
    pub quantity: i64,
    /// Only the desk may price; ignored for doctors and nurses.
    pub unit_price_paise: Option<i64>,
    #[serde(default)]
    pub is_implant: bool,
    pub lot_number: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundVitals {
    pub temp: Option<f64>,
    pub bp: Option<String>,
    pub pulse: Option<i64>,
    pub spo2: Option<i64>,
    pub pain_score: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostOpRound {
    pub id: i64,
    pub surgery_id: i64,
    pub recorded_at: String,
    pub recorded_by_name: String,
    pub vitals: Option<RoundVitals>,
    pub wound_status: Option<String>,
    pub drain_output_ml: Option<i64>,
    pub urine_output_ml: Option<i64>,
    pub pain_management: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostOpRoundInput {
    pub vitals: Option<RoundVitals>,
    pub wound_status: Option<String>,
    pub drain_output_ml: Option<i64>,
    pub urine_output_ml: Option<i64>,
    pub pain_management: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurgeryBloodInput {
    pub component: String,
    pub units: i64,
    pub urgency: Option<String>,
}

/// The booking. Charges are read only from desk users.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleSurgeryInput {
    pub visit_id: i64,
    pub admission_id: Option<i64>,
    #[serde(flatten)]
    pub plan: SurgeryPlan,
    pub ot_charge_paise: Option<i64>,
    pub surgery_charge_paise: Option<i64>,
    pub anesthesia_charge_paise: Option<i64>,
    pub blood: Option<SurgeryBloodInput>,
}

/// Fields editable until the surgery starts.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurgeryPlan {
    pub ot_room_id: i64,
    pub scheduled_date: String,
    pub scheduled_start: String,
    pub scheduled_duration_minutes: Option<i64>,
    pub primary_surgeon_id: i64,
    pub assistant_surgeon_id: Option<i64>,
    pub anesthetist_id: Option<i64>,
    pub scrub_nurse_id: Option<i64>,
    pub circulating_nurse_id: Option<i64>,
    pub procedure_name: String,
    pub diagnosis: Option<String>,
    pub anesthesia_type: Option<String>,
    pub pre_op_notes: Option<String>,
    pub fitness_status: Option<String>,
    #[serde(default)]
    pub consent_confirmed: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperativeNotesInput {
    pub intra_op_findings: Option<String>,
    pub procedure_performed: Option<String>,
    pub complications: Option<String>,
    pub estimated_blood_loss_ml: Option<i64>,
    pub post_op_plan: Option<String>,
    pub post_op_diet: Option<String>,
    pub post_op_mobility: Option<String>,
    pub post_op_drains: Option<String>,
    pub post_op_follow_up: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurgeryChargesInput {
    pub ot_charge_paise: i64,
    pub surgery_charge_paise: i64,
    pub anesthesia_charge_paise: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurgeryFilter {
    pub from: Option<String>,
    pub to: Option<String>,
    pub status: Option<String>,
    pub ot_room_id: Option<i64>,
    pub visit_id: Option<i64>,
    pub patient_id: Option<i64>,
    pub admission_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SurgeryDetail {
    pub surgery: Surgery,
    pub checklist: Checklist,
    pub consumables: Vec<Consumable>,
    pub rounds: Vec<PostOpRound>,
    pub blood_requests: Vec<BloodRequest>,
    /// Linked visit charges; `None` for roles without desk/finance access.
    pub charges: Option<Vec<VisitCharge>>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OtAlert {
    pub kind: String,
    pub surgery_id: i64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OtDashboard {
    pub date: String,
    pub surgeries: Vec<Surgery>,
    pub alerts: Vec<OtAlert>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OtSettings {
    pub enabled: bool,
    pub safety_checklist_required: bool,
    pub procedure_list: Vec<String>,
    pub default_anesthesia: BTreeMap<String, String>,
    pub report_hours_before: i64,
    pub npo_hours: i64,
    pub crossmatch_for_surgery: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsentScan {
    pub mime: String,
    /// Base64 image data.
    pub data: String,
    pub uploaded_at: String,
    pub uploaded_by_name: String,
}

/// Staff picker for scrub/circulating nurse (staff role `nurse`, active).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OtNurse {
    pub id: i64,
    pub name: String,
}
