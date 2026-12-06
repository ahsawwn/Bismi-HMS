//! Patient billing page: everything one patient owes and paid, bulk and split
//! collection, and the printable statement. Money moves only through
//! `payment_service::record_in`, so every ledger rule still applies.

use std::path::Path;

use chrono::NaiveDate;
use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{patient_billing_repo, patient_repo},
};
use crate::errors::AppError;
use crate::models::patient_billing::{
    BillingCharge, ChargeFilter, OutstandingPatient, PatientBillingSummary,
};
use crate::models::payment::PaymentRow;

mod collect;
mod statement;
mod statement_data;
#[cfg(test)]
mod tests;

pub use collect::collect_bulk_payments;
pub use statement::{statement_bytes, statement_pdf};
pub use statement_data::statement_data;

pub fn get_summary(db_path: &Path, patient_id: i64) -> Result<PatientBillingSummary, AppError> {
    let connection = db::open(db_path)?;
    summary_in(&connection, patient_id)
}

pub(crate) fn summary_in(
    connection: &Connection,
    patient_id: i64,
) -> Result<PatientBillingSummary, AppError> {
    require_patient(connection, patient_id)?;
    Ok(summarize(patient_id, &patient_billing_repo::charges(connection, patient_id)?))
}

pub fn list_charges(
    db_path: &Path,
    patient_id: i64,
    filter: ChargeFilter,
) -> Result<Vec<BillingCharge>, AppError> {
    for date in [&filter.from, &filter.to].into_iter().flatten() {
        require_date(date)?;
    }
    if !matches!(filter.status.as_deref(), None | Some("all" | "unpaid" | "partial" | "paid")) {
        return Err(AppError::Validation("invalid status filter".into()));
    }
    let connection = db::open(db_path)?;
    require_patient(&connection, patient_id)?;
    Ok(patient_billing_repo::charges(&connection, patient_id)?
        .into_iter()
        .filter(|charge| matches_filter(charge, &filter))
        .collect())
}

pub fn list_payments(db_path: &Path, patient_id: i64) -> Result<Vec<PaymentRow>, AppError> {
    let connection = db::open(db_path)?;
    require_patient(&connection, patient_id)?;
    patient_billing_repo::payments(&connection, patient_id)
}

pub fn list_outstanding_patients(
    db_path: &Path,
    since: Option<String>,
) -> Result<Vec<OutstandingPatient>, AppError> {
    if let Some(date) = &since {
        require_date(date)?;
    }
    patient_billing_repo::outstanding_patients(&db::open(db_path)?, since.as_deref())
}

/// Voided charges and charges on cancelled visits are neither billed nor owed.
pub(crate) fn summarize(patient_id: i64, charges: &[BillingCharge]) -> PatientBillingSummary {
    let live: Vec<&BillingCharge> = charges.iter().filter(|c| c.charge.status != "voided").collect();
    let unpaid: Vec<&&BillingCharge> = live.iter().filter(|c| c.charge.balance_paise > 0).collect();
    PatientBillingSummary {
        patient_id,
        total_billed_paise: live.iter().map(|c| c.charge.amount_paise).sum(),
        total_paid_paise: live.iter().map(|c| c.charge.paid_paise).sum(),
        outstanding_paise: unpaid.iter().map(|c| c.charge.balance_paise).sum(),
        oldest_unpaid_date: unpaid.iter().map(|c| c.business_date.clone()).min(),
        unpaid_charge_count: unpaid.len() as i64,
    }
}

fn matches_filter(charge: &BillingCharge, filter: &ChargeFilter) -> bool {
    let status = charge.charge.status;
    if status == "voided" && !filter.include_voided {
        return false;
    }
    let date = charge.business_date.as_str();
    if filter.from.as_deref().is_some_and(|from| date < from)
        || filter.to.as_deref().is_some_and(|to| date > to)
    {
        return false;
    }
    match filter.status.as_deref() {
        // "Unpaid" means money is still owed, so part-paid charges count too.
        Some("unpaid") => status == "unpaid" || status == "partial",
        Some("partial") => status == "partial",
        Some("paid") => status == "paid",
        _ => true,
    }
}

fn require_patient(connection: &Connection, patient_id: i64) -> Result<(), AppError> {
    patient_repo::find_by_id(connection, patient_id)?
        .map(|_| ())
        .ok_or_else(|| AppError::NotFound(format!("patient {patient_id}")))
}

pub(crate) fn require_date(date: &str) -> Result<(), AppError> {
    if date.len() == 10 && NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok() {
        Ok(())
    } else {
        Err(AppError::Validation("date must be YYYY-MM-DD".into()))
    }
}
