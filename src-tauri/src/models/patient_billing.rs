//! One patient's money: every charge with its balance, every payment, and
//! the bulk/split collection input. Balances are derived from the ledger.

use serde::{Deserialize, Serialize};

use crate::models::visit::VisitCharge;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientBillingSummary {
    pub patient_id: i64,
    /// Standing charges on visits that were not cancelled.
    pub total_billed_paise: i64,
    /// Net ledger total (payments minus reversals) on those charges.
    pub total_paid_paise: i64,
    pub outstanding_paise: i64,
    /// Business date of the oldest charge that still has a balance.
    pub oldest_unpaid_date: Option<String>,
    pub unpaid_charge_count: i64,
}

/// A charge with the visit it belongs to. A charge on a cancelled visit is
/// shown as `voided`: it can never take money.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BillingCharge {
    #[serde(flatten)]
    pub charge: VisitCharge,
    pub business_date: String,
    pub visit_status: String,
    pub invoice_number: Option<String>,
    pub doctor_name: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChargeFilter {
    /// `all`, `unpaid` (any balance left), `partial` or `paid`; default `all`.
    pub status: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    #[serde(default)]
    pub include_voided: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkCharge {
    pub charge_id: i64,
    pub amount_paise: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkSplit {
    pub method: String,
    pub amount_paise: i64,
    pub reference: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkCollect {
    pub patient_id: i64,
    pub charges: Vec<BulkCharge>,
    pub splits: Vec<BulkSplit>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkCollectResult {
    pub payment_ids: Vec<i64>,
    pub collected_paise: i64,
    pub summary: PatientBillingSummary,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutstandingPatient {
    pub patient_id: i64,
    pub name: String,
    pub phone: Option<String>,
    pub outstanding_paise: i64,
    pub oldest_unpaid_date: String,
    pub charge_count: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatementRange {
    pub patient_id: i64,
    pub from_date: String,
    pub to_date: String,
}

/// Everything the statement prints, shared by the Rust builder and the pdfme
/// template (`get_patient_statement_data`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatementData {
    pub hospital_name: String,
    pub patient_id: i64,
    pub patient_name: String,
    pub cnic: Option<String>,
    pub phone: Option<String>,
    pub from_date: String,
    pub to_date: String,
    pub total_billed_paise: i64,
    pub total_paid_paise: i64,
    pub outstanding_paise: i64,
    pub visits: Vec<StatementVisit>,
    pub payments: Vec<StatementPayment>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatementVisit {
    pub visit_id: i64,
    /// Invoice number, or "Visit #12" before one is issued.
    pub label: String,
    pub business_date: String,
    pub doctor_name: Option<String>,
    pub charges: Vec<StatementCharge>,
    pub amount_paise: i64,
    pub paid_paise: i64,
    pub balance_paise: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatementCharge {
    pub description: String,
    pub amount_paise: i64,
    pub paid_paise: i64,
    pub balance_paise: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatementPayment {
    pub business_date: String,
    /// Display label, e.g. "Card".
    pub method: String,
    pub charge_description: String,
    pub reference: Option<String>,
    /// Negative for a reversal.
    pub amount_paise: i64,
    pub reversal: bool,
}
