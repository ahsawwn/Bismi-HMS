use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SalaryPayment {
    pub id: i64,
    pub staff_id: i64,
    pub staff_name: String,
    pub month: String,
    pub amount_paise: i64,
    pub paid_on: String,
    pub payment_method: String,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSalaryPayment {
    pub staff_id: i64,
    pub month: String,
    pub amount_paise: i64,
    pub paid_on: String,
    pub payment_method: String,
    pub notes: Option<String>,
}
