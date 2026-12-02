use serde::{Deserialize, Serialize};

pub const TROLLEY_FORMS: [&str; 5] = ["injection", "tablet", "syrup", "inhaler", "solution"];
/// Reasons staff pick when using stock; disposal has its own path.
pub const CONSUME_REASONS: [&str; 2] = ["emergency", "routine"];
pub const DISPOSAL_REASON: &str = "expired-disposal";

/// A par-list entry with its stock summed across batches. `usable_qty`
/// leaves out expired batches, which may only be disposed.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrolleyItem {
    pub id: i64,
    pub name: String,
    pub generic_name: Option<String>,
    pub form: Option<String>,
    pub strength: Option<String>,
    pub unit: String,
    pub min_qty: i64,
    pub max_qty: i64,
    pub active: bool,
    pub created_at: String,
    pub total_qty: i64,
    pub usable_qty: i64,
    pub expired_qty: i64,
    pub lowest_expiry: Option<String>,
    pub needs_restock: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrolleyBatch {
    pub id: i64,
    pub trolley_item_id: i64,
    pub item_name: String,
    pub batch_no: String,
    pub expiry_on: String,
    pub qty: i64,
    pub source_pharmacy_item_id: Option<i64>,
    pub source_pharmacy_item_name: Option<String>,
    pub source_pharmacy_batch_no: Option<String>,
    pub restocked_at: String,
    pub disposed_at: Option<String>,
    pub expired: bool,
    pub days_to_expiry: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrolleyItemDetail {
    pub item: TrolleyItem,
    /// Batches with stock, oldest expiry first (FEFO).
    pub batches: Vec<TrolleyBatch>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveTrolleyItem {
    pub name: String,
    pub generic_name: Option<String>,
    pub form: Option<String>,
    pub strength: Option<String>,
    pub unit: String,
    pub min_qty: i64,
    pub max_qty: i64,
    #[serde(default = "default_true")]
    pub active: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestockTrolley {
    pub trolley_item_id: i64,
    pub batch_no: String,
    pub expiry_on: String,
    pub qty: i64,
    pub source_pharmacy_item_id: i64,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsumeTrolley {
    pub trolley_stock_id: i64,
    pub qty: i64,
    pub visit_id: Option<i64>,
    pub patient_name: Option<String>,
    pub reason: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisposeTrolleyStock {
    pub trolley_stock_id: i64,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsumeResult {
    pub consumption_id: i64,
    pub visit_charge_id: Option<i64>,
    pub charge_paise: Option<i64>,
    pub item: TrolleyItem,
}

/// One restock or consumption, local time. `action` is `restock`,
/// `consume` or `dispose`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrolleyActivity {
    pub key: String,
    pub action: String,
    pub at: String,
    pub user_name: Option<String>,
    pub trolley_item_id: i64,
    pub item_name: String,
    pub batch_no: String,
    pub expiry_on: String,
    pub qty: i64,
    pub visit_id: Option<i64>,
    pub patient_name: Option<String>,
    pub reason: Option<String>,
    pub notes: Option<String>,
    pub source_pharmacy_item_name: Option<String>,
    pub source_pharmacy_batch_no: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrolleyStatus {
    pub item_count: i64,
    pub low_count: i64,
    pub empty_count: i64,
    pub expiring_count: i64,
    pub critical_count: i64,
    pub expired_count: i64,
    pub warning_days: i64,
    pub critical_days: i64,
}

/// A main-pharmacy item with stock, offered as a restock source.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrolleySource {
    pub id: i64,
    pub name: String,
    pub strength: Option<String>,
    pub unit: String,
    pub stock_qty: i64,
    pub batch_no: Option<String>,
    pub expiry_on: Option<String>,
}

/// An open visit in an open shift: the only visits a charge can go on.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrolleyVisitOption {
    pub visit_id: i64,
    pub patient_name: String,
    pub patient_phone: Option<String>,
    pub created_at: String,
}
