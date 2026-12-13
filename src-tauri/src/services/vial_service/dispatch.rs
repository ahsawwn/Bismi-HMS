//! Referral tubes leave in a dispatch to the external lab (name from
//! `whatsapp.idc_name`). The lab dispatches, receives or cancels; the desk books
//! what the hospital paid the external lab as an expense on its own shift. The
//! patient's charge for the test is separate and collected as usual.

use std::path::Path;

use rusqlite::{params, TransactionBehavior};

use crate::db::{self, repositories::{daily_record_repo, dispatch_repo, expense_repo, settings_repo, shift_repo, visit_vial_repo}};
use crate::errors::AppError;
use crate::models::expense::CreateExpense;
use crate::models::role::Capability;
use crate::models::user::SessionUser;
use crate::models::vial::{CreateDispatch, DispatchPayment, ExternalDispatch, VisitVial};
use crate::services::{audit_service, shift_service};

fn sees_money(actor: &SessionUser) -> bool {
    actor.permissions.iter().any(|cap| matches!(cap, Capability::Desk | Capability::Finance | Capability::Admin))
}

fn redact(actor: &SessionUser, mut dispatch: ExternalDispatch) -> ExternalDispatch {
    if !sees_money(actor) {
        dispatch.cost_paise = None;
        dispatch.expected_cost_paise = None;
    }
    dispatch
}

pub fn awaiting(db_path: &Path) -> Result<Vec<VisitVial>, AppError> {
    visit_vial_repo::awaiting_dispatch(&db::open(db_path)?)
}

pub fn list(db_path: &Path, actor: &SessionUser, status: Option<String>) -> Result<Vec<ExternalDispatch>, AppError> {
    let status = status.filter(|value| !value.trim().is_empty());
    if status.as_deref().is_some_and(|value| !["dispatched", "received", "cancelled"].contains(&value)) {
        return Err(AppError::Validation("status must be dispatched, received or cancelled".into()));
    }
    let rows = dispatch_repo::list(&db::open(db_path)?, status.as_deref())?;
    Ok(rows.into_iter().map(|row| redact(actor, row)).collect())
}

pub fn create(db_path: &Path, actor: &SessionUser, input: CreateDispatch) -> Result<ExternalDispatch, AppError> {
    if input.visit_vial_ids.is_empty() || input.visit_vial_ids.len() > 100 {
        return Err(AppError::Validation("choose 1-100 tubes".into()));
    }
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let waiting: Vec<i64> = visit_vial_repo::awaiting_dispatch(&tx)?.iter().map(|vial| vial.id).collect();
    if let Some(id) = input.visit_vial_ids.iter().find(|id| !waiting.contains(id)) {
        return Err(AppError::Domain { code: "VIAL_NOT_DISPATCHABLE", message: format!("Tube #{id} is not a collected referral tube waiting to go") });
    }
    let lab_name = settings_repo::get(&tx, "whatsapp.idc_name")?.filter(|name| !name.trim().is_empty()).unwrap_or_else(|| "IDC".into());
    let notes = input.notes.as_deref().map(str::trim).filter(|text| !text.is_empty());
    let id = dispatch_repo::insert(&tx, &lab_name, actor.id, notes)?;
    for vial_id in &input.visit_vial_ids {
        dispatch_repo::add_vial(&tx, id, *vial_id)?;
        visit_vial_repo::set_status(&tx, *vial_id, "collected", "dispatched_external", None)?;
        tx.execute(
            "UPDATE lab_orders SET referral_sample_collected = 1 WHERE is_referral = 1 AND id IN \
             (SELECT i.lab_order_id FROM test_vial_assignments a JOIN lab_order_items i ON i.id = a.lab_order_item_id \
              WHERE a.visit_vial_id = ?1)",
            params![vial_id],
        )?;
    }
    let summary = format!("{} tube(s) to {lab_name}", input.visit_vial_ids.len());
    audit_service::record_in(&tx, "lab.dispatch.create", "external_dispatch", Some(&id.to_string()), &summary, Some(&actor.username))?;
    let dispatch = dispatch_repo::find(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("dispatch {id}")))?;
    tx.commit()?;
    Ok(redact(actor, dispatch))
}

/// `received` (the external lab has the tubes) or `cancelled` (tubes stay here).
pub fn finish(db_path: &Path, actor: &SessionUser, id: i64, to: &str) -> Result<ExternalDispatch, AppError> {
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let current = dispatch_repo::find(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("dispatch {id}")))?;
    if to == "cancelled" && current.paid {
        return Err(AppError::Domain { code: "DISPATCH_PAID", message: "A dispatch with a booked cost cannot be cancelled".into() });
    }
    if !dispatch_repo::finish(&tx, id, to, actor.id)? {
        return Err(AppError::Domain { code: "DISPATCH_NOT_OPEN", message: format!("Dispatch #{id} is already {}", current.status) });
    }
    if to == "cancelled" {
        for vial_id in dispatch_repo::release_vials(&tx, id)? {
            visit_vial_repo::set_status(&tx, vial_id, "dispatched_external", "collected", None)?;
        }
    }
    audit_service::record_in(&tx, &format!("lab.dispatch.{to}"), "external_dispatch", Some(&id.to_string()), &current.lab_name, Some(&actor.username))?;
    let dispatch = dispatch_repo::find(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("dispatch {id}")))?;
    tx.commit()?;
    Ok(redact(actor, dispatch))
}

/// The desk books what the external lab charged as an expense on its shift.
pub fn pay(db_path: &Path, actor: &SessionUser, id: i64, input: DispatchPayment) -> Result<ExternalDispatch, AppError> {
    if input.cost_paise <= 0 || input.cost_paise > 100_000_000 {
        return Err(AppError::Validation("enter what the external lab charged".into()));
    }
    let receipt = input.receipt_number.as_deref().map(str::trim).filter(|text| !text.is_empty());
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let session = shift_service::require_active_session(&tx, actor.id)?;
    let shift = shift_repo::find_by_id(&tx, session.shift_id)?.ok_or_else(|| AppError::NotFound("shift".into()))?;
    daily_record_repo::assert_not_finalized(&tx, &shift.business_date)?;
    let dispatch = dispatch_repo::find(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("dispatch {id}")))?;
    let expense = expense_repo::create(&tx, &CreateExpense {
        shift_id: Some(shift.id),
        category: "supplies".into(),
        description: format!("External lab {}: dispatch #{id}, {} tube(s)", dispatch.lab_name, dispatch.vials.len()),
        amount_paise: input.cost_paise,
        spent_on: shift.business_date.clone(),
        ..Default::default()
    })?;
    if !dispatch_repo::set_payment(&tx, id, input.cost_paise, receipt, actor.id, expense.id)? {
        return Err(AppError::Domain { code: "DISPATCH_ALREADY_PAID", message: "This dispatch's cost is already booked (or it was cancelled)".into() });
    }
    let summary = format!("supplies expense of {} paisa on {}: {}", input.cost_paise, shift.business_date, expense.description);
    audit_service::record_in(&tx, "expense.create", "expense", Some(&expense.id.to_string()), &summary, Some(&actor.username))?;
    let dispatch = dispatch_repo::find(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("dispatch {id}")))?;
    tx.commit()?;
    Ok(redact(actor, dispatch))
}
