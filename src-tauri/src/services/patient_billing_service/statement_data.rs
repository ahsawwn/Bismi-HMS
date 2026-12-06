//! Gathers one patient's statement for a date range: standing charges whose
//! visit falls in the range, grouped by visit, and every ledger row on them.

use std::path::Path;

use crate::db::{
    self,
    repositories::{patient_billing_repo, patient_repo, settings_repo},
};
use crate::errors::AppError;
use crate::models::patient_billing::{
    BillingCharge, StatementCharge, StatementData, StatementPayment, StatementRange, StatementVisit,
};
use crate::models::payment::method_label;

pub fn statement_data(db_path: &Path, range: &StatementRange) -> Result<StatementData, AppError> {
    super::require_date(&range.from_date)?;
    super::require_date(&range.to_date)?;
    if range.from_date > range.to_date {
        return Err(AppError::Validation("from must not be later than to".into()));
    }
    let connection = db::open(db_path)?;
    let patient = patient_repo::find_by_id(&connection, range.patient_id)?
        .ok_or_else(|| AppError::NotFound(format!("patient {}", range.patient_id)))?;
    let charges: Vec<BillingCharge> = patient_billing_repo::charges(&connection, patient.id)?
        .into_iter()
        .filter(|c| c.charge.status != "voided")
        .filter(|c| c.business_date >= range.from_date && c.business_date <= range.to_date)
        .collect();
    let ids: Vec<i64> = charges.iter().map(|c| c.charge.id).collect();
    let payments = patient_billing_repo::payments(&connection, patient.id)?
        .into_iter()
        .filter(|row| ids.contains(&row.payment.charge_id))
        .map(|row| StatementPayment {
            business_date: row.payment.business_date,
            method: method_label(&row.payment.method).to_owned(),
            charge_description: row.charge_description,
            reference: row.payment.reference,
            amount_paise: row.payment.amount_paise,
            reversal: row.payment.reversal_of_payment_id.is_some(),
        })
        .collect();
    let summary = super::summarize(patient.id, &charges);
    let hospital_name = settings_repo::get(&connection, "hospital.name")?
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "Bismi Complex Hospital".into());
    Ok(StatementData {
        hospital_name,
        patient_id: patient.id,
        patient_name: patient.name,
        cnic: patient.cnic,
        phone: patient.phone,
        from_date: range.from_date.clone(),
        to_date: range.to_date.clone(),
        total_billed_paise: summary.total_billed_paise,
        total_paid_paise: summary.total_paid_paise,
        outstanding_paise: summary.outstanding_paise,
        visits: group(charges),
        payments,
    })
}

/// Charges arrive oldest first, so visits keep the order of their first charge.
fn group(charges: Vec<BillingCharge>) -> Vec<StatementVisit> {
    let mut visits: Vec<StatementVisit> = Vec::new();
    for row in charges {
        let charge = row.charge;
        let index = match visits.iter().position(|visit| visit.visit_id == charge.visit_id) {
            Some(index) => index,
            None => {
                visits.push(StatementVisit {
                visit_id: charge.visit_id,
                label: row.invoice_number.unwrap_or_else(|| format!("Visit #{}", charge.visit_id)),
                business_date: row.business_date,
                doctor_name: row.doctor_name,
                charges: Vec::new(),
                amount_paise: 0,
                paid_paise: 0,
                balance_paise: 0,
                });
                visits.len() - 1
            }
        };
        let visit = &mut visits[index];
        visit.amount_paise += charge.amount_paise;
        visit.paid_paise += charge.paid_paise;
        visit.balance_paise += charge.balance_paise.max(0);
        visit.charges.push(StatementCharge {
            description: charge.description,
            amount_paise: charge.amount_paise,
            paid_paise: charge.paid_paise,
            balance_paise: charge.balance_paise,
        });
    }
    visits
}
