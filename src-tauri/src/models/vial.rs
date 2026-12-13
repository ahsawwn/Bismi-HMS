//! Sample tubes (migrations 050/051): the tube catalogue, which tubes each test
//! needs, tubes collected per visit, and referral tubes sent to an external lab.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VialType {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub cap_color: Option<String>,
    pub default_volume_ml: Option<f64>,
    pub common_uses: Option<String>,
    pub active: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveVialType {
    pub code: String,
    pub name: String,
    pub cap_color: Option<String>,
    pub default_volume_ml: Option<f64>,
    pub common_uses: Option<String>,
    #[serde(default = "yes")]
    pub active: bool,
    #[serde(default)]
    pub sort_order: i64,
}

fn yes() -> bool {
    true
}

/// One tube a test needs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestVial {
    pub vial_type_id: i64,
    #[serde(default)]
    pub vial_type_name: String,
    #[serde(default)]
    pub cap_color: Option<String>,
    pub volume_ml: f64,
    #[serde(default = "one")]
    pub quantity: i64,
    #[serde(default)]
    pub notes: Option<String>,
}

fn one() -> i64 {
    1
}

/// Tubes to draw for a visit, grouped by tube type. Referral (external lab)
/// tests get their own tubes because those leave the building.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VialRequirement {
    pub vial_type: VialType,
    pub referral: bool,
    pub quantity: i64,
    pub volume_ml: f64,
    pub test_names: Vec<String>,
    /// Tubes of this group already collected and not rejected.
    pub collected: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionRequirements {
    pub visit_id: i64,
    pub barcode_required: bool,
    pub required: Vec<VialRequirement>,
    pub collected: Vec<VisitVial>,
    /// Ordered tests whose test has no tube configured.
    pub unconfigured_tests: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitVial {
    pub id: i64,
    pub visit_id: i64,
    pub vial_type_id: i64,
    pub vial_type_name: String,
    pub cap_color: Option<String>,
    pub barcode: String,
    pub volume_ml: Option<f64>,
    pub collected_at: String,
    pub collected_by_name: Option<String>,
    pub status: String,
    pub rejection_reason: Option<String>,
    pub referral: bool,
    pub lab_order_item_ids: Vec<i64>,
    pub test_names: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectVial {
    pub vial_type_id: i64,
    #[serde(default)]
    pub referral: bool,
    #[serde(default)]
    pub barcode: Option<String>,
    #[serde(default)]
    pub volume_ml: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordCollection {
    pub visit_id: i64,
    pub vials: Vec<CollectVial>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalDispatch {
    pub id: i64,
    pub lab_name: String,
    pub status: String,
    pub dispatched_at: String,
    pub dispatched_by_name: Option<String>,
    pub notes: Option<String>,
    pub received_at: Option<String>,
    pub receipt_number: Option<String>,
    /// Money: `None` for roles without desk or finance access.
    pub cost_paise: Option<i64>,
    /// Sum of the tests' external costs (money: `None` like `cost_paise`).
    pub expected_cost_paise: Option<i64>,
    pub paid: bool,
    pub vials: Vec<DispatchVial>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DispatchVial {
    pub visit_vial_id: i64,
    pub visit_id: i64,
    pub barcode: String,
    pub vial_type_name: String,
    pub patient_name: Option<String>,
    pub test_names: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDispatch {
    pub visit_vial_ids: Vec<i64>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DispatchPayment {
    pub cost_paise: i64,
    #[serde(default)]
    pub receipt_number: Option<String>,
}
