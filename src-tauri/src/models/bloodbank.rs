//! Blood bank DTOs. Unit cost is money: it is `None` for every role without
//! finance access (doctor, lab, nurse never see it).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BloodUnit {
    pub id: i64,
    pub bag_number: String,
    pub blood_group: String,
    pub component: String,
    pub collected_on: String,
    pub expiry_on: String,
    pub status: String,
    pub source_blood_bank: Option<String>,
    pub source_ref: Option<String>,
    pub received_at: String,
    pub received_by_name: Option<String>,
    pub cost_paise: Option<i64>,
    pub notes: Option<String>,
    pub status_changed_at: Option<String>,
    pub status_reason: Option<String>,
    /// Days from today (local) to expiry; negative once expired.
    pub days_to_expiry: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiveUnit {
    pub bag_number: String,
    pub blood_group: String,
    pub component: String,
    pub collected_on: String,
    /// From the bag label; computed from the component when omitted.
    pub expiry_on: Option<String>,
    pub cost_paise: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiveUnitsInput {
    pub source_blood_bank: Option<String>,
    pub source_ref: Option<String>,
    pub units: Vec<ReceiveUnit>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitFilter {
    pub blood_group: Option<String>,
    pub component: Option<String>,
    pub status: Option<String>,
    pub expiry_from: Option<String>,
    pub expiry_to: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BloodRequest {
    pub id: i64,
    pub visit_id: i64,
    pub patient_id: Option<i64>,
    pub patient_name: String,
    pub patient_blood_group: Option<String>,
    pub token_label: Option<String>,
    pub requested_by_name: String,
    pub requested_at: String,
    pub component: String,
    pub units_requested: i64,
    pub urgency: String,
    pub indication: Option<String>,
    pub status: String,
    pub notes: Option<String>,
    pub closed_at: Option<String>,
    pub close_reason: Option<String>,
    /// Compatible cross-matches still standing.
    pub matched_count: i64,
    pub verified_count: i64,
    pub issued_count: i64,
    pub transfused_count: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRequestInput {
    pub visit_id: i64,
    pub component: String,
    pub units_requested: i64,
    pub urgency: Option<String>,
    pub indication: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrossMatch {
    pub id: i64,
    pub blood_request_id: i64,
    pub blood_unit_id: i64,
    pub bag_number: String,
    pub unit_blood_group: String,
    pub component: String,
    pub expiry_on: String,
    pub unit_status: String,
    pub patient_blood_group: String,
    pub compatibility: String,
    pub method: Option<String>,
    pub cross_matched_at: String,
    pub cross_matched_by: i64,
    pub cross_matched_by_name: String,
    pub verified_by_name: Option<String>,
    pub verified_at: Option<String>,
    pub notes: Option<String>,
    pub released_at: Option<String>,
    pub transfusion_id: Option<i64>,
    /// Snapshotted when the cross-match is created: the patient's latest HGB
    /// (within 7 days) or `None` with `patient_hb_source = "missing"`.
    pub patient_hb: Option<f64>,
    /// Snapshotted from `donor_screenings` the first time the Cross-Match
    /// Report is generated for this row.
    pub donor_hb: Option<f64>,
    /// "lab_result", "manual" or "missing".
    pub patient_hb_source: Option<String>,
    pub patient_hb_source_ref: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DonorScreening {
    pub blood_unit_id: i64,
    pub hb: Option<f64>,
    pub hb_method: Option<String>,
    pub hbsag: Option<String>,
    pub anti_hcv: Option<String>,
    pub hiv: Option<String>,
    pub typhidot: Option<String>,
    pub vdrl: Option<String>,
    pub mp: Option<String>,
    pub screened_at: Option<String>,
    pub screened_by_name: Option<String>,
    pub notes: Option<String>,
}

impl DonorScreening {
    /// Any reactive/positive marker: the unit must not be issued.
    pub fn is_reactive(&self) -> bool {
        matches!(self.hbsag.as_deref(), Some("reactive"))
            || matches!(self.anti_hcv.as_deref(), Some("reactive"))
            || matches!(self.hiv.as_deref(), Some("reactive"))
            || matches!(self.typhidot.as_deref(), Some("reactive"))
            || matches!(self.vdrl.as_deref(), Some("reactive"))
            || matches!(self.mp.as_deref(), Some("positive"))
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDonorScreeningInput {
    pub blood_unit_id: i64,
    pub hb: Option<f64>,
    pub hb_method: Option<String>,
    pub hbsag: Option<String>,
    pub anti_hcv: Option<String>,
    pub hiv: Option<String>,
    pub typhidot: Option<String>,
    pub vdrl: Option<String>,
    pub mp: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetPatientHbInput {
    pub request_id: i64,
    pub hb: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchUnit {
    pub unit_id: i64,
    /// Serological result from the bench; `compatible` when omitted.
    pub result: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchUnitsInput {
    pub request_id: i64,
    pub units: Vec<MatchUnit>,
    pub method: Option<String>,
    /// The group the lab found. Required when the patient record has none;
    /// must agree with the record when it has one.
    pub patient_blood_group: Option<String>,
}

/// A unit in stock as seen for one request: the matrix verdict is the server's.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitCandidate {
    pub unit: BloodUnit,
    pub compatible: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchCandidates {
    pub request: BloodRequest,
    pub patient_blood_group: Option<String>,
    pub candidates: Vec<UnitCandidate>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TransfusionVitals {
    pub temp: Option<f64>,
    pub bp: Option<String>,
    pub pulse: Option<i64>,
    pub spo2: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Transfusion {
    pub id: i64,
    pub cross_match_id: i64,
    pub blood_request_id: i64,
    pub visit_id: i64,
    pub patient_name: String,
    pub bag_number: String,
    pub blood_group: String,
    pub component: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub started_by_name: String,
    pub ended_by_name: Option<String>,
    pub pre_vitals: Option<TransfusionVitals>,
    pub post_vitals: Option<TransfusionVitals>,
    pub reaction: Option<String>,
    pub reaction_details: Option<String>,
    pub units_given: i64,
    pub notes: Option<String>,
    pub reviewed_by_name: Option<String>,
    pub reviewed_at: Option<String>,
    pub review_notes: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransfusionFilter {
    pub from: Option<String>,
    pub to: Option<String>,
    pub reaction_only: Option<bool>,
    pub unreviewed_only: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EndTransfusionInput {
    pub post_vitals: TransfusionVitals,
    pub reaction: Option<String>,
    pub reaction_details: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryCell {
    pub blood_group: String,
    pub component: String,
    pub status: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LowStock {
    pub blood_group: String,
    /// Available whole blood + packed red cells of this group.
    pub available: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BloodDashboard {
    pub inventory: Vec<InventoryCell>,
    pub expiring: Vec<BloodUnit>,
    pub low_stock: Vec<LowStock>,
    pub active_requests: i64,
    pub urgent_requests: i64,
    pub received_today: i64,
    pub issued_today: i64,
    pub transfused_today: i64,
    pub settings: BloodBankSettings,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BloodBankSettings {
    pub enabled: bool,
    pub expiry_warning_days: i64,
    pub require_second_verification: bool,
    pub low_stock_threshold: i64,
    pub require_reaction_review: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitBlood {
    pub requests: Vec<BloodRequest>,
    pub cross_matches: Vec<CrossMatch>,
    pub transfusions: Vec<Transfusion>,
}

/// The ward nurse's Blood tab: issued units waiting, and this stay's transfusions.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdmissionBlood {
    pub visit_id: Option<i64>,
    pub patient_blood_group: Option<String>,
    pub ready: Vec<CrossMatch>,
    pub transfusions: Vec<Transfusion>,
}
