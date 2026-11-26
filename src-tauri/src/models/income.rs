use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Income {
    pub id: i64,
    pub source: String,
    pub description: String,
    pub amount_paise: i64,
    pub payment_method: String,
    pub received_on: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateIncome {
    pub source: String,
    pub description: String,
    pub amount_paise: i64,
    pub payment_method: String,
    pub received_on: String,
}
