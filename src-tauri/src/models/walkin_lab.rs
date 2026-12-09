use serde::{Deserialize, Serialize};

use crate::models::patient::DeskPatient;

/// Money taken at the counter when the walk-in is registered.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkinPayment {
    pub amount_paise: i64,
    pub method: String,
    #[serde(default)]
    pub reference: Option<String>,
}

/// A desk walk-in for lab tests only: no doctor, no token.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateWalkinLab {
    #[serde(default)]
    pub patient_id: Option<i64>,
    #[serde(default)]
    pub new_patient: Option<DeskPatient>,
    #[serde(default)]
    pub allow_second_visit: bool,
    #[serde(default)]
    pub test_ids: Vec<i64>,
    #[serde(default)]
    pub profile_ids: Vec<i64>,
    /// Left out = pay later at the desk; the receipt then shows the balance.
    #[serde(default)]
    pub payment: Option<WalkinPayment>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkinLabResult {
    pub visit_id: i64,
    pub patient_id: i64,
    pub patient_name: String,
    pub lab_order_id: i64,
    /// Host local `YYYY-MM-DD HH:MM:SS`.
    pub reporting_at: String,
    /// "Today, 6:30 PM", as printed.
    pub reporting_time: String,
    pub total_paise: i64,
    pub paid_paise: i64,
    pub balance_paise: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptLine {
    pub description: String,
    pub amount_paise: i64,
}

/// Everything printed on the 80mm walk-in lab receipt.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkinLabReceipt {
    pub visit_id: i64,
    pub hospital_name: String,
    pub hospital_phone: Option<String>,
    pub date: String,
    pub time: String,
    pub patient_name: String,
    pub cnic: Option<String>,
    pub phone: Option<String>,
    pub items: Vec<ReceiptLine>,
    pub total_paise: i64,
    pub paid_paise: i64,
    pub balance_paise: i64,
    /// "Cash", "Cash + Card"; None when nothing was paid.
    pub payment_method: Option<String>,
    pub reporting_at: String,
    pub reporting_time: String,
}

/// Settings → Lab → Reporting times. Hours per category and the buffer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TurnaroundSettings {
    pub hematology_hours: i64,
    pub biochemistry_hours: i64,
    pub serology_hours: i64,
    pub microbiology_hours: i64,
    pub pathology_hours: i64,
    pub urine_hours: i64,
    pub default_hours: i64,
    pub buffer_percent: i64,
}
