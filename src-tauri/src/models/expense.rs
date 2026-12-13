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
    pub attributed_to_type: Option<String>,
    pub attributed_to_id: Option<i64>,
    pub expense_kind: String,
    /// The staff member's or doctor's name, read with the row.
    pub attributed_to_name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateExpense {
    pub shift_id: Option<i64>,
    pub category: String,
    pub description: String,
    pub amount_paise: i64,
    pub spent_on: String,
    /// `staff`, `doctor`, `none` or absent (migration 054).
    #[serde(default)]
    pub attributed_to_type: Option<String>,
    #[serde(default)]
    pub attributed_to_id: Option<i64>,
    #[serde(default = "general_kind")]
    pub expense_kind: String,
}

fn general_kind() -> String {
    "general".into()
}

impl Default for CreateExpense {
    fn default() -> Self {
        Self {
            shift_id: None,
            category: "other".into(),
            description: String::new(),
            amount_paise: 0,
            spent_on: String::new(),
            attributed_to_type: None,
            attributed_to_id: None,
            expense_kind: general_kind(),
        }
    }
}

/// Filters for `list_expenses`; every field is optional.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseFilter {
    #[serde(default)]
    pub attributed_to_type: Option<String>,
    #[serde(default)]
    pub attributed_to_id: Option<i64>,
    #[serde(default)]
    pub expense_kind: Option<String>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
}
