//! Desk walk-in for lab tests only: patient, a visit with no doctor and no
//! token (`visit_type = 'walkin_lab'`), the lab order and its charges, the
//! money taken at the counter and a reporting time, all in one transaction.

use std::path::Path;

use chrono::Local;
use rusqlite::TransactionBehavior;

use crate::db::{
    self,
    repositories::{ipd_repo, patient_search_repo, walkin_lab_repo},
};
use crate::errors::AppError;
use crate::models::lab::CreateLabOrder;
use crate::models::payment::RecordPayment;
use crate::models::user::{Role, SessionUser};
use crate::models::visit::CreateVisit;
use crate::models::walkin_lab::{CreateWalkinLab, TurnaroundSettings, WalkinLabResult, WalkinPayment};
use crate::services::events::EventBus;
use crate::services::{
    audit_service, lab_notifications, lab_service, patient_service, payment_service,
    permission_service, shift_service, visit_service,
};

pub mod receipt;
pub mod turnaround;
#[cfg(test)]
mod tests;

pub use turnaround::{compute_reporting_time, format_reporting_time};

pub const VISIT_TYPE: &str = "walkin_lab";
const NOTE: &str = "Walk-in lab";

pub fn create(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    input: CreateWalkinLab,
) -> Result<WalkinLabResult, AppError> {
    if !matches!(actor.role, Role::Admin | Role::Reception) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Your role cannot register walk-in lab patients".into(),
        });
    }
    if input.test_ids.is_empty() && input.profile_ids.is_empty() {
        return Err(AppError::Validation("select at least one lab test".into()));
    }
    if input.new_patient.is_some() {
        permission_service::require(db_path, actor, "edit_patients")?;
    }
    if input.payment.is_some() {
        permission_service::require(db_path, actor, "record_payment")?;
    }

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let shift = shift_service::require_active_shift_named(&transaction, &actor.username)?;
    let patient_id = match (input.patient_id, input.new_patient) {
        (Some(id), None) => id,
        (None, Some(new)) => patient_service::register_in(&transaction, actor, new)?.id,
        _ => return Err(AppError::Validation("choose an existing patient or enter a new one".into())),
    };
    if !input.allow_second_visit {
        if let Some(open) = patient_service::open_visit_on(&transaction, patient_id, &shift.business_date)? {
            let token = open.token_label.unwrap_or_else(|| "no token".into());
            return Err(AppError::Domain {
                code: "VISIT_ALREADY_OPEN",
                message: format!(
                    "This patient already has an open visit today ({token}). Add the tests to that \
                     visit, or create a separate walk-in lab visit?"
                ),
            });
        }
    }
    let visit = visit_service::create_in(
        &transaction,
        &CreateVisit {
            shift_id: shift.id,
            patient_id,
            doctor_id: None,
            notes: Some(input.notes.as_deref().map(str::trim).filter(|n| !n.is_empty()).unwrap_or(NOTE).to_owned()),
        },
    )?;
    ipd_repo::set_visit_type(&transaction, visit.id, VISIT_TYPE)?;
    let order = lab_service::create_order_in(
        &transaction,
        CreateLabOrder {
            visit_id: visit.id,
            test_ids: input.test_ids,
            profile_ids: input.profile_ids,
            notes: None,
        },
    )?;
    if let Some(payment) = input.payment {
        collect(&transaction, visit.id, payment, &actor.username)?;
    }
    let now = Local::now().naive_local();
    let due = compute_reporting_time(&transaction, visit.id, now)?;
    let reporting_at = due.format(turnaround::LOCAL_FORMAT).to_string();
    walkin_lab_repo::set_report_due(&transaction, visit.id, &reporting_at)?;
    let charges = walkin_lab_repo::lab_charges(&transaction, visit.id)?;
    let total_paise: i64 = charges.iter().map(|c| c.amount_paise).sum();
    let paid_paise: i64 = charges.iter().map(|c| c.paid_paise).sum();
    audit_service::record_in(
        &transaction,
        "walkin_lab.created",
        "visit",
        Some(&visit.id.to_string()),
        &format!("Walk-in lab for {}: {} of {} paisa paid", visit.patient_name, paid_paise, total_paise),
        Some(&actor.username),
    )?;
    patient_search_repo::record_view(&transaction, actor.id, patient_id)?;
    transaction.commit()?;
    lab_notifications::order_created(db_path, events, &order, actor);

    Ok(WalkinLabResult {
        visit_id: visit.id,
        patient_id,
        patient_name: visit.patient_name,
        lab_order_id: order.id,
        reporting_time: format_reporting_time(due, now),
        reporting_at,
        total_paise,
        paid_paise,
        balance_paise: total_paise - paid_paise,
    })
}

/// One counter payment spread over the lab charges, oldest first. Every row
/// goes through `payment_service::record_in` (shift, reference, overpayment).
fn collect(
    connection: &rusqlite::Connection,
    visit_id: i64,
    payment: WalkinPayment,
    actor: &str,
) -> Result<(), AppError> {
    if payment.amount_paise <= 0 {
        return Ok(());
    }
    let charges = walkin_lab_repo::lab_charges(connection, visit_id)?;
    let total: i64 = charges.iter().map(|c| c.amount_paise - c.paid_paise).sum();
    if payment.amount_paise > total {
        return Err(AppError::Domain {
            code: "AMOUNT_EXCEEDS_BALANCE",
            message: "Amount is more than the tests cost".into(),
        });
    }
    let mut left = payment.amount_paise;
    for charge in charges {
        let take = left.min(charge.amount_paise - charge.paid_paise);
        if take <= 0 {
            continue;
        }
        let record = RecordPayment {
            charge_id: charge.id,
            amount_paise: take,
            method: payment.method.clone(),
            reference: payment.reference.clone(),
            notes: Some("Walk-in lab".into()),
        };
        payment_service::record_in(connection, record, actor)?;
        left -= take;
        if left == 0 {
            break;
        }
    }
    Ok(())
}

pub fn turnaround_settings(db_path: &Path) -> Result<TurnaroundSettings, AppError> {
    turnaround::settings(&db::open(db_path)?)
}

pub fn save_turnaround_settings(
    db_path: &Path,
    actor: &SessionUser,
    input: TurnaroundSettings,
) -> Result<TurnaroundSettings, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    turnaround::save_settings(&transaction, &input)?;
    audit_service::record_in(
        &transaction,
        "settings.lab_turnaround",
        "settings",
        None,
        "Updated lab reporting times",
        Some(&actor.username),
    )?;
    let saved = turnaround::settings(&transaction)?;
    transaction.commit()?;
    Ok(saved)
}
