use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyItem {
    pub id: i64,
    pub name: String,
    pub form: Option<String>,
    pub strength: Option<String>,
    pub unit: String,
    pub stock_qty: i64,
    pub reorder_level: i64,
    pub purchase_price_paise: i64,
    pub sale_price_paise: i64,
    pub batch_no: Option<String>,
    pub expiry_on: Option<String>,
    pub active: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePharmacyItem {
    pub name: String,
    pub form: Option<String>,
    pub strength: Option<String>,
    pub unit: String,
    pub opening_stock: i64,
    pub reorder_level: i64,
    pub purchase_price_paise: i64,
    pub sale_price_paise: i64,
    pub batch_no: Option<String>,
    pub expiry_on: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePharmacyItem {
    pub name: String,
    pub form: Option<String>,
    pub strength: Option<String>,
    pub unit: String,
    pub reorder_level: i64,
    pub purchase_price_paise: i64,
    pub sale_price_paise: i64,
    pub batch_no: Option<String>,
    pub expiry_on: Option<String>,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyMovement {
    pub id: i64,
    pub item_id: i64,
    pub item_name: String,
    pub kind: String,
    pub qty_change: i64,
    pub unit_price_paise: i64,
    pub total_paise: i64,
    pub visit_id: Option<i64>,
    pub supplier: Option<String>,
    pub reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePharmacyMovement {
    pub item_id: i64,
    pub kind: String,
    pub qty_change: i64,
    pub unit_price_paise: i64,
    pub visit_id: Option<i64>,
    pub supplier: Option<String>,
    pub reason: Option<String>,
}
