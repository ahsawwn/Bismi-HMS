//! Disposing of an expired batch in the open cycle. Expired stock is never
//! dispensed; it leaves only this way (or at close).

use std::path::Path;

use super::dispense::text;
use super::{day, domain, now, require_open, stamp, Actor};
use crate::db::{
    self,
    repositories::{
        night_cycle_repo, night_item_repo,
        night_stock_repo::{self, NewMovement},
    },
};
use crate::errors::AppError;
use crate::models::night_pharmacy::{DiscardNightStock, NightBatch, DISCARD};
use crate::services::audit_service;

/// Disposes of the rest of an expired batch in the open cycle.
pub fn discard_expired(
    db_path: &Path,
    input: DiscardNightStock,
    actor: Actor<'_>,
) -> Result<NightBatch, AppError> {
    let notes = text(Some(&input.notes), 300, "notes")?
        .ok_or_else(|| AppError::Validation("say why the batch is disposed".into()))?;
    let at = now();
    let today = day(at);
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    crate::services::shift_service::require_active_session_named(&transaction, actor.name)?;
    let cycle = require_open(&transaction)?;
    let batch = night_stock_repo::find(&transaction, &today, input.night_stock_id)?
        .filter(|b| b.cycle_id == cycle.id)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "night batch {} in the open cycle",
                input.night_stock_id
            ))
        })?;
    if !batch.expired {
        return Err(domain(
            "BATCH_NOT_EXPIRED",
            format!("Batch {} has not expired", batch.batch_no),
        ));
    }
    if batch.qty_remaining == 0 {
        return Err(domain(
            "NOTHING_TO_DISPOSE",
            format!("Batch {} is empty", batch.batch_no),
        ));
    }
    let item = night_item_repo::find(&transaction, &today, batch.night_item_id)?
        .ok_or_else(|| AppError::NotFound(format!("night item {}", batch.night_item_id)))?;
    night_stock_repo::take(
        &transaction,
        batch.id,
        batch.qty_remaining,
        Some("discarded_qty"),
    )?;
    night_stock_repo::insert_movement(
        &transaction,
        &NewMovement {
            cycle_id: cycle.id,
            item_id: item.id,
            stock_id: Some(batch.id),
            kind: DISCARD,
            qty: batch.qty_remaining,
            unit_price_paise: item.sale_price_paise,
            visit_id: None,
            visit_charge_id: None,
            income_id: None,
            patient_name: None,
            payment_method: None,
            pharmacy_movement_id: None,
            notes: Some(&notes),
            created_at: &stamp(at),
            user_id: actor.id,
        },
    )?;
    night_cycle_repo::add_total(
        &transaction,
        cycle.id,
        DISCARD,
        batch.qty_remaining * item.sale_price_paise,
    )?;
    audit_service::record_in(
        &transaction,
        "night_pharmacy.discard",
        "night_pharmacy_stock",
        Some(&batch.id.to_string()),
        &format!(
            "Disposed {} x{} (batch {}, expired {})",
            item.name, batch.qty_remaining, batch.batch_no, batch.expiry_on
        ),
        Some(actor.name),
    )?;
    let batch = night_stock_repo::find(&transaction, &today, batch.id)?
        .ok_or_else(|| AppError::NotFound("night batch".into()))?;
    transaction.commit()?;
    Ok(batch)
}
