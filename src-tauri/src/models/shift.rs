use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shift {
    pub id: i64,
    pub shift_type: String,
    pub business_date: String,
    pub opened_at: String,
    pub opened_by: Option<String>,
    pub opening_cash_paise: i64,
    pub closed_at: Option<String>,
    pub closed_by: Option<String>,
    pub closing_cash_expected_paise: Option<i64>,
    pub closing_cash_actual_paise: Option<i64>,
    pub notes: Option<String>,
}

/// Shell context for every signed-in role. Deliberately carries no cash amounts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftContext {
    pub id: i64,
    pub shift_type: String,
    pub business_date: String,
    pub opened_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenShift {
    pub shift_type: String,
    pub business_date: String,
    pub opened_by: Option<String>,
    pub opening_cash_paise: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloseShift {
    pub shift_id: i64,
    pub actual_cash_paise: i64,
    pub notes: Option<String>,
}
