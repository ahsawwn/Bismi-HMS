//! Bulk and split collection: several charges paid by one or more payment
//! methods in one transaction. Each split is spread oldest charge first; a
//! split that spans two charges becomes two ledger rows.

use std::collections::HashSet;
use std::path::Path;

use rusqlite::TransactionBehavior;

use crate::db::{self, repositories::patient_billing_repo};
use crate::errors::AppError;
use crate::models::patient_billing::{BulkCollect, BulkCollectResult, BulkSplit};
use crate::models::payment::RecordPayment;
use crate::services::payment_service;

/// One ledger row to write: (charge id, split index, amount).
pub(super) type Allocation = (i64, usize, i64);

pub fn collect_bulk_payments(
    db_path: &Path,
    input: BulkCollect,
    actor: &str,
) -> Result<BulkCollectResult, AppError> {
    validate_shape(&input)?;
    let mut connection = db::open(db_path)?;
    // Immediate: two desks collecting the same balances must not both pass.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    super::require_patient(&transaction, input.patient_id)?;
    let owned = patient_billing_repo::charges(&transaction, input.patient_id)?;
    // `owned` is oldest first, so the targets come out in FIFO order.
    let mut targets = Vec::with_capacity(input.charges.len());
    for row in &owned {
        let Some(wanted) = input.charges.iter().find(|c| c.charge_id == row.charge.id) else {
            continue;
        };
        if row.charge.status == "voided" {
            return Err(domain("CHARGE_VOIDED", &format!("{} was voided", row.charge.description)));
        }
        if wanted.amount_paise > row.charge.balance_paise {
            return Err(domain(
                "AMOUNT_EXCEEDS_BALANCE",
                &format!("Amount for {} exceeds its balance", row.charge.description),
            ));
        }
        targets.push((row.charge.id, wanted.amount_paise));
    }
    if targets.len() != input.charges.len() {
        return Err(domain("CHARGE_NOT_FOR_PATIENT", "A selected charge does not belong to this patient"));
    }
    let notes = input.notes.as_deref().map(str::trim).filter(|n| !n.is_empty());
    let mut payment_ids = Vec::new();
    for (charge_id, split_index, amount_paise) in allocate(&targets, &input.splits) {
        let split = &input.splits[split_index];
        let record = RecordPayment {
            charge_id,
            amount_paise,
            method: split.method.clone(),
            reference: split.reference.clone(),
            notes: Some(notes.map_or_else(|| "Bulk collection".to_owned(), str::to_owned)),
        };
        payment_ids.push(payment_service::record_in(&transaction, record, actor)?);
    }
    let summary = super::summary_in(&transaction, input.patient_id)?;
    transaction.commit()?;
    Ok(BulkCollectResult {
        payment_ids,
        collected_paise: targets.iter().map(|(_, amount)| amount).sum(),
        summary,
    })
}

fn validate_shape(input: &BulkCollect) -> Result<(), AppError> {
    if input.charges.is_empty() {
        return Err(AppError::Validation("select at least one charge".into()));
    }
    if input.splits.is_empty() {
        return Err(AppError::Validation("add at least one payment".into()));
    }
    let mut seen = HashSet::new();
    if !input.charges.iter().all(|charge| seen.insert(charge.charge_id)) {
        return Err(AppError::Validation("a charge is listed twice".into()));
    }
    if input.charges.iter().any(|c| c.amount_paise <= 0)
        || input.splits.iter().any(|s| s.amount_paise <= 0)
    {
        return Err(AppError::Validation("amounts must be greater than zero".into()));
    }
    let charges: i64 = input.charges.iter().map(|c| c.amount_paise).sum();
    let splits: i64 = input.splits.iter().map(|s| s.amount_paise).sum();
    if charges != splits {
        return Err(domain(
            "BULK_TOTAL_MISMATCH",
            &format!(
                "Payments add up to {} but the selected charges need {}",
                crate::reports::pdf::format_pkr(splits),
                crate::reports::pdf::format_pkr(charges)
            ),
        ));
    }
    Ok(())
}

/// Spreads the splits, in order, over the targets, oldest first. The totals
/// are equal (checked before), so every target is filled exactly.
pub(super) fn allocate(targets: &[(i64, i64)], splits: &[BulkSplit]) -> Vec<Allocation> {
    let mut remaining: Vec<i64> = targets.iter().map(|(_, amount)| *amount).collect();
    let mut rows = Vec::new();
    let mut cursor = 0;
    for (split_index, split) in splits.iter().enumerate() {
        let mut left = split.amount_paise;
        while left > 0 && cursor < targets.len() {
            let take = left.min(remaining[cursor]);
            if take > 0 {
                rows.push((targets[cursor].0, split_index, take));
                remaining[cursor] -= take;
                left -= take;
            }
            if remaining[cursor] == 0 {
                cursor += 1;
            }
        }
    }
    rows
}

fn domain(code: &'static str, message: &str) -> AppError {
    AppError::Domain { code, message: message.into() }
}
