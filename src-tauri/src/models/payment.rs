use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const CASH: &str = "cash";

/// Every accepted payment method with its display label, in report order.
pub const METHODS: [(&str, &str); 8] = [
    (CASH, "Cash"),
    ("card", "Card"),
    ("jazzcash", "JazzCash"),
    ("easypaisa", "Easypaisa"),
    ("raast", "Raast"),
    ("bank_transfer", "Bank Transfer"),
    ("cheque", "Cheque"),
    ("other", "Other"),
];

pub fn is_method(code: &str) -> bool {
    METHODS.iter().any(|(method, _)| *method == code)
}

pub fn method_label(code: &str) -> &str {
    METHODS
        .iter()
        .find(|(method, _)| *method == code)
        .map_or(code, |(_, label)| *label)
}

/// One ledger row. Reversals are rows of their own with a negative amount.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub id: i64,
    pub charge_id: i64,
    pub shift_id: i64,
    pub business_date: String,
    pub amount_paise: i64,
    pub method: String,
    pub reference: Option<String>,
    pub received_at: String,
    pub received_by: Option<i64>,
    pub received_by_name: Option<String>,
    pub notes: Option<String>,
    pub reversal_of_payment_id: Option<i64>,
    pub reversed_at: Option<String>,
    pub reversed_reason: Option<String>,
}

/// A payment with the visit it belongs to, for the payment history page.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentRow {
    #[serde(flatten)]
    pub payment: Payment,
    pub visit_id: i64,
    pub patient_name: String,
    pub charge_description: String,
}

/// `unpaid` / `partial` / `paid` / `voided`, always derived from the ledger.
pub fn charge_status(amount_paise: i64, paid_paise: i64, voided: bool) -> &'static str {
    if voided {
        "voided"
    } else if amount_paise - paid_paise <= 0 {
        "paid"
    } else if paid_paise > 0 {
        "partial"
    } else {
        "unpaid"
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChargeState {
    pub charge_id: i64,
    pub visit_id: i64,
    pub amount_paise: i64,
    pub paid_paise: i64,
    pub balance_paise: i64,
    pub status: &'static str,
    pub payments: Vec<Payment>,
}

/// Net money received per method, with a key for every method.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentsSummary {
    pub business_date: String,
    pub by_method: MethodTotals,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct MethodTotals(pub BTreeMap<&'static str, i64>);

impl MethodTotals {
    pub fn from_rows(rows: Vec<(String, i64)>) -> Self {
        let mut totals: BTreeMap<&'static str, i64> =
            METHODS.iter().map(|(method, _)| (*method, 0)).collect();
        for (method, amount) in rows {
            if let Some(total) = totals.get_mut(method.as_str()) {
                *total += amount;
            }
        }
        Self(totals)
    }

    pub fn get(&self, method: &str) -> i64 {
        self.0.get(method).copied().unwrap_or(0)
    }

    pub fn total(&self) -> i64 {
        self.0.values().sum()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordPayment {
    pub charge_id: i64,
    pub amount_paise: i64,
    pub method: String,
    pub reference: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReversePayment {
    pub reason: String,
}

/// How to treat money already received on a charge that is being voided.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoidRefund {
    /// Give it back the way each payment came in.
    SameMethod,
    /// Give all of it back by `refund_method`.
    DifferentMethod,
    /// Keep the money; only the charge is voided.
    Keep,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoidCharge {
    pub reason: String,
    /// Required when the charge has money on it, so it is never lost silently.
    pub refund: Option<VoidRefund>,
    pub refund_method: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentFilter {
    pub from: String,
    pub to: String,
    pub method: Option<String>,
    pub patient: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RaastQrInput {
    pub amount_paise: i64,
    pub bill_reference: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaastQr {
    pub payload: String,
    pub qr_data_url: String,
}

/// What the desk needs to collect money; the wallet numbers are read out to
/// patients, everything else stays in admin settings.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentPreferences {
    pub raast_enabled: bool,
    pub jazzcash_enabled: bool,
    pub jazzcash_number: String,
    pub easypaisa_enabled: bool,
    pub easypaisa_number: String,
    pub require_reference_for_non_cash: bool,
}

/// Figures shown while closing a shift. Only cash is counted; the other
/// methods are for reconciling against the bank and wallet statements.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftCloseSummary {
    pub shift_id: i64,
    pub opening_cash_paise: i64,
    pub cash_received_paise: i64,
    pub expenses_paise: i64,
    pub expected_cash_paise: i64,
    pub by_method: MethodTotals,
    pub total: i64,
}
