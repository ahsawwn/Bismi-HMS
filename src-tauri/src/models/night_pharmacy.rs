//! Night pharmacy: a 23:00 → 08:00 cycle. Times are local `YYYY-MM-DD HH:MM:SS`.

use serde::{Deserialize, Serialize};

pub const RESTOCK: &str = "restock";
pub const DISPENSE: &str = "dispense";
pub const RETURN: &str = "return";
pub const DISCARD: &str = "discard";

/// A night-list entry. `on_hand`/`expired_qty` are the open cycle's stock.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NightItem {
    pub id: i64,
    pub pharmacy_item_id: i64,
    pub pharmacy_item_name: String,
    pub main_stock_qty: i64,
    pub main_batch_no: Option<String>,
    pub main_expiry_on: Option<String>,
    pub name: String,
    pub generic_name: Option<String>,
    pub form: Option<String>,
    pub strength: Option<String>,
    pub unit: String,
    pub reorder_par: i64,
    pub max_par: i64,
    pub sale_price_paise: i64,
    pub active: bool,
    pub received_qty: i64,
    pub on_hand: i64,
    pub expired_qty: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveNightItem {
    pub pharmacy_item_id: i64,
    pub name: String,
    pub generic_name: Option<String>,
    pub form: Option<String>,
    pub strength: Option<String>,
    pub unit: String,
    pub reorder_par: i64,
    pub max_par: i64,
    pub sale_price_paise: i64,
    #[serde(default = "default_true")]
    pub active: bool,
}

fn default_true() -> bool {
    true
}

/// A main-pharmacy item not yet on the night list, with last-30-day sales.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NightCandidate {
    pub pharmacy_item_id: i64,
    pub name: String,
    pub form: Option<String>,
    pub strength: Option<String>,
    pub unit: String,
    pub stock_qty: i64,
    pub sale_price_paise: i64,
    pub sold_30d: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NightBatch {
    pub id: i64,
    pub cycle_id: i64,
    pub night_item_id: i64,
    pub item_name: String,
    pub batch_no: String,
    pub expiry_on: String,
    pub qty_received: i64,
    pub qty_remaining: i64,
    pub returned_qty: i64,
    pub discarded_qty: i64,
    pub source_pharmacy_item_id: Option<i64>,
    pub received_at: String,
    pub expired: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NightStock {
    pub cycle_id: Option<i64>,
    pub items: Vec<NightItem>,
    /// Batches of the open cycle, oldest expiry first (FEFO).
    pub batches: Vec<NightBatch>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NightCycle {
    pub id: i64,
    pub business_date: String,
    pub opened_at: String,
    pub opened_by_name: Option<String>,
    pub opened_forced: bool,
    pub closed_at: Option<String>,
    pub closed_by_name: Option<String>,
    pub closed_forced: bool,
    pub status: String,
    pub total_restock_paise: i64,
    pub total_dispensed_paise: i64,
    pub total_returned_paise: i64,
    pub total_discarded_paise: i64,
    pub notes: Option<String>,
    pub restocked_items: i64,
    /// Units unaccounted for: received − dispensed − discarded − returned − on hand.
    pub gap_qty: i64,
}

/// A cycle after open or close, with what staff should know.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CycleOutcome {
    pub cycle: NightCycle,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NightMovement {
    pub id: i64,
    pub cycle_id: i64,
    pub kind: String,
    pub night_item_id: i64,
    pub item_name: String,
    pub batch_no: Option<String>,
    pub expiry_on: Option<String>,
    pub qty: i64,
    pub unit_price_paise: i64,
    pub total_paise: i64,
    pub visit_id: Option<i64>,
    pub patient_name: Option<String>,
    pub payment_method: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub user_name: Option<String>,
}

/// One item in one cycle. `gap` is zero for a clean cycle.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscrepancyLine {
    pub cycle_id: i64,
    pub business_date: String,
    pub night_item_id: i64,
    pub item_name: String,
    pub received: i64,
    pub dispensed: i64,
    pub discarded: i64,
    pub returned: i64,
    pub on_hand: i64,
    pub gap: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CycleDetail {
    pub cycle: NightCycle,
    pub movements: Vec<NightMovement>,
    pub lines: Vec<DiscrepancyLine>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NightStatus {
    pub now: String,
    pub cycle: Option<NightCycle>,
    pub last_closed: Option<NightCycle>,
    pub open_time: String,
    pub close_time: String,
    pub auto_open_enabled: bool,
    pub auto_close_enabled: bool,
    pub in_night_window: bool,
    pub can_open_now: bool,
    pub can_close_now: bool,
    pub next_open_at: String,
    pub next_close_at: Option<String>,
    /// In the night window, past open time + 5 min, and no cycle ran tonight.
    pub auto_open_missed: bool,
    /// Tonight's cycle already ran and was closed.
    pub ran_tonight: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DispenseLine {
    pub night_item_id: i64,
    pub qty: i64,
    /// A specific batch; without it the oldest-expiry batches are used.
    pub night_stock_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DispenseNight {
    pub items: Vec<DispenseLine>,
    pub visit_id: Option<i64>,
    pub patient_name: Option<String>,
    pub payment_method: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DispenseResult {
    pub cycle_id: i64,
    pub movement_ids: Vec<i64>,
    pub total_paise: i64,
    pub visit_charge_ids: Vec<i64>,
    pub income_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscardNightStock {
    pub night_stock_id: i64,
    pub notes: String,
}
