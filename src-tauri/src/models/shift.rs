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
    /// Reception-issued 6-digit code; required for everyone except admin.
    #[serde(default, alias = "otp_code")]
    pub otp_code: Option<String>,
}

/// Admin-managed label shown in the shift picker. `code` is the stable key
/// stored on historical shifts, so it is immutable after creation.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftDefinition {
    pub id: i64,
    pub code: String,
    pub label: String,
    pub active: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateShiftDefinition {
    pub code: String,
    pub label: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShiftDefinition {
    pub label: String,
    pub active: bool,
    pub sort_order: i64,
}
