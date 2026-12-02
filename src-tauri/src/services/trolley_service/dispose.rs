//! Disposal of an expired batch: removes all that is left and bills no one.

use std::path::Path;

use super::stock::{domain, optional_text};
use super::usage::load_batch;
use super::{load_item, Actor};
use crate::db::{
    self,
    repositories::trolley_stock_repo::{self, NewConsumption},
};
use crate::errors::AppError;
use crate::models::trolley::{DisposeTrolleyStock, TrolleyItem, DISPOSAL_REASON};
use crate::services::audit_service;

/// Removes everything left in an expired batch. Never bills anyone.
pub fn dispose_expired(
    db_path: &Path,
    input: DisposeTrolleyStock,
    actor: Actor<'_>,
) -> Result<TrolleyItem, AppError> {
    let notes = optional_text(Some(&input.notes), 300, "notes")?
        .ok_or_else(|| AppError::Validation("notes are required for a disposal".into()))?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    crate::services::shift_service::require_active_session_named(&transaction, actor.name)?;
    let batch = load_batch(&transaction, input.trolley_stock_id)?;
    if !batch.expired {
        return Err(domain(
            "BATCH_NOT_EXPIRED",
            format!(
                "Batch {} expires on {}; only expired batches are disposed",
                batch.batch_no, batch.expiry_on
            ),
        ));
    }
    if batch.qty == 0 {
        return Err(domain(
            "NOTHING_TO_DISPOSE",
            format!("Batch {} is already empty", batch.batch_no),
        ));
    }
    trolley_stock_repo::take_from_batch(&transaction, batch.id, batch.qty)?;
    let consumption_id = trolley_stock_repo::insert_consumption(
        &transaction,
        &NewConsumption {
            stock_id: batch.id,
            visit_id: None,
            patient_name: None,
            qty: batch.qty,
            user_id: actor.id,
            reason: DISPOSAL_REASON,
            notes: Some(&notes),
            visit_charge_id: None,
        },
    )?;
    trolley_stock_repo::mark_disposed(&transaction, batch.id, actor.id)?;
    audit_service::record_in(
        &transaction,
        "trolley.dispose",
        "trolley_consumption",
        Some(&consumption_id.to_string()),
        &format!(
            "Disposed {} x{} of expired batch {} (exp {})",
            batch.item_name, batch.qty, batch.batch_no, batch.expiry_on
        ),
        Some(actor.name),
    )?;
    let item = load_item(&transaction, batch.trolley_item_id)?;
    transaction.commit()?;
    Ok(item)
}
