use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Expense {
    pub id: i64,
    pub shift_id: Option<i64>,
    pub category: String,
    pub description: String,
    pub amount_paise: i64,
    pub spent_on: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateExpense {
    pub shift_id: Option<i64>,
    pub category: String,
    pub description: String,
    pub amount_paise: i64,
    pub spent_on: String,
}
