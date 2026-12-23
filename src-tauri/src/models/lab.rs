use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabTest {
    pub id: i64,
    pub name: String,
    pub category: Option<String>,
    pub sample_type: Option<String>,
    /// Omitted for doctor/lab reads so no billing amount leaves the service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_paise: Option<i64>,
    pub reference_range: Option<String>,
    pub unit: Option<String>,
    pub active: bool,
    pub created_at: String,
    pub code: Option<String>,
    pub formula: Option<String>,
    pub result_type: String,
    /// Order items that use this test, and how many carry a result.
    pub order_count: i64,
    pub result_count: i64,
    /// `all`, or `lab_only` for referral tests the lab adds itself.
    pub visibility: String,
    /// Performed at an external lab (IDC) vs in-house. Independent of
    /// `visibility`: never hides a test from ordering, just tags who does it.
    #[serde(default)]
    pub is_external: bool,
    #[serde(default)]
    pub ranges: Vec<LabReferenceRange>,
}

pub fn default_result_type() -> String {
    "numeric".into()
}

pub fn default_visibility() -> String {
    "all".into()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateLabTest {
    pub name: String,
    pub category: Option<String>,
    pub sample_type: Option<String>,
    pub price_paise: i64,
    pub reference_range: Option<String>,
    pub unit: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub formula: Option<String>,
    #[serde(default = "default_result_type")]
    pub result_type: String,
    #[serde(default = "default_visibility")]
    pub visibility: String,
    #[serde(default)]
    pub is_external: bool,
    #[serde(default)]
    pub ranges: Vec<LabReferenceRange>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateLabTest {
    pub name: String,
    pub category: Option<String>,
    pub sample_type: Option<String>,
    pub price_paise: i64,
    pub reference_range: Option<String>,
    pub unit: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub formula: Option<String>,
    #[serde(default = "default_result_type")]
    pub result_type: String,
    /// None keeps the stored value, so a client that does not know the field
    /// (an older phone) never turns a lab-only test back into "all".
    #[serde(default)]
    pub visibility: Option<String>,
    #[serde(default)]
    pub is_external: bool,
    #[serde(default)]
    pub ranges: Vec<LabReferenceRange>,
    pub active: bool,
}

impl Default for CreateLabTest {
    fn default() -> Self {
        Self {
            name: String::new(),
            category: None,
            sample_type: None,
            price_paise: 0,
            reference_range: None,
            unit: None,
            code: None,
            formula: None,
            result_type: default_result_type(),
            visibility: default_visibility(),
            is_external: false,
            ranges: Vec::new(),
        }
    }
}

impl Default for UpdateLabTest {
    fn default() -> Self {
        let c = CreateLabTest::default();
        Self {
            name: c.name,
            category: c.category,
            sample_type: c.sample_type,
            price_paise: c.price_paise,
            reference_range: c.reference_range,
            unit: c.unit,
            code: c.code,
            formula: c.formula,
            result_type: c.result_type,
            visibility: None,
            is_external: c.is_external,
            ranges: c.ranges,
            active: true,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabOrderItem {
    pub id: i64,
    pub lab_order_id: i64,
    pub lab_test_id: i64,
    pub test_name: String,
    /// Omitted for doctor/lab reads so no billing amount leaves the service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_paise: Option<i64>,
    pub result_value: Option<String>,
    pub result_notes: Option<String>,
    pub completed_at: Option<String>,
    pub refused_at: Option<String>,
    pub refused_reason: Option<String>,
    /// Set when the test came from a profile; bundle-priced members share the
    /// profile's single charge instead of having their own.
    pub ordered_via_profile_id: Option<i64>,
    pub result_type: String,
    /// True once the value was written by the formula engine.
    pub auto_computed: bool,
    /// The test has a formula, so its value is never typed by hand.
    pub is_calculated: bool,
    /// Range resolved for the patient's gender/age (filled by lab_results).
    pub reference_range: Option<LabReferenceRange>,
    /// Numeric result crosses a critical bound of the resolved range (filled
    /// by lab_results, alongside `reference_range`). Informational for every
    /// role, so never redacted.
    #[serde(default)]
    pub is_critical: bool,
    /// Formula input codes that still have no numeric result.
    pub pending_inputs: Vec<String>,
    /// Set when a lab tech typed a value over the auto-computed one. Kept
    /// until explicitly reverted; the formula engine will not overwrite it.
    pub manual_override_reason: Option<String>,
    pub manual_override_by: Option<i64>,
    pub manual_override_by_name: Option<String>,
    pub manual_override_at: Option<String>,
    #[serde(skip)]
    pub test_code: Option<String>,
    #[serde(skip)]
    pub formula: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabOrder {
    pub id: i64,
    pub visit_id: i64,
    pub patient_id: Option<i64>,
    pub patient_name: Option<String>,
    pub patient_cnic: Option<String>,
    pub doctor_name: Option<String>,
    /// The visit's queue token; unique per doctor and day, not globally.
    pub token_label: Option<String>,
    pub status: String,
    pub ordered_at: String,
    pub completed_at: Option<String>,
    pub notes: Option<String>,
    /// Sent out to the external lab (IDC) through the lab's referral flow.
    pub is_referral: bool,
    pub referral_shared_at: Option<String>,
    pub items: Vec<LabOrderItem>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabOrderSummary {
    pub id: i64,
    pub visit_id: i64,
    pub patient_id: Option<i64>,
    pub patient_name: Option<String>,
    pub patient_cnic: Option<String>,
    pub doctor_name: Option<String>,
    /// The visit's queue token; unique per doctor and day, not globally.
    pub token_label: Option<String>,
    pub status: String,
    pub ordered_at: String,
    pub completed_at: Option<String>,
    pub test_count: i64,
    pub is_referral: bool,
}

/// A named panel of tests sold at a bundle price (`lab_profiles.price_paise`).
/// The price is omitted for clinical roles, so no billing amount is ever sent
/// to lab or doctor.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabProfile {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub sample_type: Option<String>,
    pub active: bool,
    pub created_at: String,
    pub test_ids: Vec<i64>,
    pub test_count: usize,
    pub code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_paise: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateLabProfile {
    pub name: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub sample_type: Option<String>,
    pub test_ids: Vec<i64>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub price_paise: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateLabProfile {
    pub name: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub sample_type: Option<String>,
    pub active: bool,
    pub test_ids: Vec<i64>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub price_paise: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetLabTestPrice {
    pub price_paise: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateLabOrder {
    pub visit_id: i64,
    #[serde(default)]
    pub test_ids: Vec<i64>,
    /// Profiles are expanded into their tests by the service, never trusted
    /// directly from the client for billing.
    #[serde(default)]
    pub profile_ids: Vec<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetLabOrderStatus {
    pub status: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordLabResult {
    pub result_value: Option<String>,
    pub result_notes: Option<String>,
    /// Opt-in: lets a lab tech type a value over a calculated test's
    /// auto-computed result. Requires `manual_reason` (min 10 chars).
    #[serde(default)]
    pub manual_override: bool,
    #[serde(default)]
    pub manual_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefuseLabItem {
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LabReferenceRange {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub lab_test_id: i64,
    pub gender: Option<String>,
    pub age_min_months: Option<i64>,
    pub age_max_months: Option<i64>,
    pub min_value: Option<f64>,
    pub max_value: Option<f64>,
    /// Life-threatening bounds, distinct from the ordinary low/high range:
    /// a value can be HIGH without being critical, or inside range at all
    /// (ranges and critical bounds are independent per migration 066).
    #[serde(default)]
    pub critical_low: Option<f64>,
    #[serde(default)]
    pub critical_high: Option<f64>,
    pub text_range: Option<String>,
    pub unit: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub sort_order: i64,
}

/// One earlier result of a test, for the report's Trend column.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PriorResult {
    /// `YYYY-MM-DD` the earlier order was completed (hospital time).
    pub order_date: String,
    pub result_value: String,
    pub numeric_value: Option<f64>,
    /// "LOW", "HIGH" or "Normal" against the range; null without one.
    pub flag: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestHistory {
    pub lab_test_id: i64,
    /// Blank for a test with no catalogue code.
    pub test_code: String,
    pub test_name: String,
    /// "numeric" or "positive_negative"; text tests never get history.
    pub result_type: String,
    /// Oldest first, at most `ReportLabHistory::count`.
    pub prior_results: Vec<PriorResult>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportLabHistory {
    /// Settings → Lab "Show prior results"; when false `tests` is empty.
    pub enabled: bool,
    pub count: u8,
    pub tests: Vec<TestHistory>,
    /// Sample/order sibling data for the printed report (sample type,
    /// collection/received/report timestamps, referred-by, verification QR,
    /// per-test method). Always present, every field individually optional.
    pub meta: LabReportMeta,
    /// Reviewed interpretation text (`catalog_service::interpretations::
    /// reviewed_for`) for every test on this order. Never includes a row a
    /// medical director has not reviewed.
    pub interpretations: Vec<LabInterpretation>,
    /// `lab_history::compute_delta_flags` keyed by test code, for this
    /// order's numeric tests with a recorded result.
    pub delta_flags: HashMap<String, DeltaFlag>,
}

/// `lab_tests.method` for one test on the order (migration 066; not read
/// anywhere before this).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestMethod {
    pub lab_test_id: i64,
    pub method: Option<String>,
}

/// Sample/order metadata the lab report template needs beside the test
/// results themselves. Built fresh on every read — nothing here is cached.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabReportMeta {
    /// Distinct, comma-joined `lab_tests.sample_type` values ordered for this
    /// test; `None` when no test on the order has one set.
    pub sample_type: Option<String>,
    /// Earliest `visit_vials.collected_at` for the order's visit (UTC).
    pub collected_at: Option<String>,
    /// Earliest `external_lab_dispatches.received_at` among this order's
    /// tubes (UTC); `None` unless a referral tube has come back.
    pub received_at: Option<String>,
    /// Host local time at the moment this payload was built.
    pub report_generated_at: Option<String>,
    /// The visit's doctor name, or `"Self"` when the visit has no doctor
    /// (e.g. a walk-in lab visit).
    pub referred_by: Option<String>,
    /// `data:image/png;base64,…` from `document_verification::qr("BISMI-LAB", lab_order_id)`.
    pub qr_data_uri: String,
    pub test_methods: Vec<TestMethod>,
}

/// A current result's change against the immediately preceding one, for a
/// delta check (e.g. creatinine, Hb, K). Absent from the map, never built,
/// when there is no prior result or the prior value is `0`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeltaFlag {
    pub percent_change: f64,
    pub significant: bool,
}

/// One catalog edit applied to many tests at once.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkLabTestUpdate {
    pub test_ids: Vec<i64>,
    /// `set_price` | `adjust_price` | `set_category` | `deactivate` | `activate` |
    /// `mark_in_house` | `mark_external`
    pub action: String,
    #[serde(default)]
    pub price_paise: Option<i64>,
    /// Whole percent for `adjust_price`, e.g. 10 or -5.
    #[serde(default)]
    pub percent: Option<i64>,
    #[serde(default)]
    pub category: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkLabTestResult {
    pub updated: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabSeedResult {
    pub tests_added: i64,
    pub profiles_added: i64,
    pub duplicates_skipped: i64,
}

/// One row of `lab_test_interpretations` (migration 053): clinical meaning
/// for an abnormal flag on a test. `reviewed_at` is only set once a medical
/// director has reviewed the wording through `interpretations::review` —
/// `interpretations::reviewed_for` is the only reader allowed to surface
/// this text, and only for rows where it is set. Surfaced on the printed
/// lab report's `ReportLabHistory::interpretations` (Task 8).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabInterpretation {
    pub id: i64,
    pub lab_test_id: i64,
    /// `low` | `high` | `critical_low` | `critical_high`
    pub flag: String,
    pub short_meaning: String,
    pub long_meaning: Option<String>,
    /// `note` | `warning` | `urgent`
    pub severity: String,
    pub reviewed_by_doctor_id: Option<i64>,
    pub reviewed_at: Option<String>,
}
