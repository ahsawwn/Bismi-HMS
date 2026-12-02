//! Consumption from the trolley, optionally billed to a visit. Expired stock
//! is never dispensed; it goes through `dispose`.

use std::path::Path;

use super::stock::{check_qty, domain, optional_text};
use super::{load_item, today, Actor};
use crate::db::{
    self,
    repositories::{
        trolley_activity_repo, trolley_batch_repo,
        trolley_stock_repo::{self, NewConsumption},
    },
};
use crate::errors::AppError;
use crate::models::trolley::{ConsumeResult, ConsumeTrolley, TrolleyBatch, CONSUME_REASONS};
use crate::models::visit::CreateVisitCharge;
use crate::services::{audit_service, visit_service};

pub(super) fn load_batch(
    connection: &rusqlite::Connection,
    id: i64,
) -> Result<TrolleyBatch, AppError> {
    trolley_batch_repo::find_batch(connection, today(), id)?
        .ok_or_else(|| AppError::NotFound(format!("trolley batch {id}")))
}

/// Uses stock from one batch. A visit-linked use adds a pharmacy charge at the
/// source item's sale price; use outside a visit needs a patient name.
pub fn consume(
    db_path: &Path,
    input: ConsumeTrolley,
    actor: Actor<'_>,
) -> Result<ConsumeResult, AppError> {
    check_qty(input.qty)?;
    if !CONSUME_REASONS.contains(&input.reason.as_str()) {
        return Err(AppError::Validation(
            "reason must be emergency or routine".into(),
        ));
    }
    let notes = optional_text(input.notes.as_deref(), 300, "notes")?;
    let patient_name = optional_text(input.patient_name.as_deref(), 100, "patient name")?;
    if input.visit_id.is_none() && patient_name.is_none() {
        return Err(AppError::Validation(
            "patient name is required when no visit is linked".into(),
        ));
    }

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    crate::services::shift_service::require_active_session_named(&transaction, actor.name)?;
    let batch = load_batch(&transaction, input.trolley_stock_id)?;
    if batch.expired {
        return Err(domain(
            "BATCH_EXPIRED",
            format!(
                "Cannot dispense expired batch {} — dispose it instead",
                batch.batch_no
            ),
        ));
    }
    if input.qty > batch.qty {
        return Err(domain(
            "INSUFFICIENT_STOCK",
            format!("Only {} left in batch {}", batch.qty, batch.batch_no),
        ));
    }
    let (charge_id, charge_paise) = match input.visit_id {
        Some(visit_id) => {
            let unit_price = match batch.source_pharmacy_item_id {
                Some(source) => trolley_activity_repo::sale_price(&transaction, source)?,
                None => 0,
            };
            let quantity = if input.qty > 1 {
                format!(" x{}", input.qty)
            } else {
                String::new()
            };
            let charge = visit_service::add_charge_in(
                &transaction,
                CreateVisitCharge {
                    visit_id,
                    category: "pharmacy".into(),
                    description: format!(
                        "Trolley: {} ({}){quantity}",
                        batch.item_name, batch.batch_no
                    ),
                    amount_paise: unit_price * input.qty,
                    paid_method: None,
                    paid_reference: None,
                },
                actor.name,
            )?;
            (Some(charge.id), Some(charge.amount_paise))
        }
        None => (None, None),
    };
    trolley_stock_repo::take_from_batch(&transaction, batch.id, input.qty)?;
    let consumption_id = trolley_stock_repo::insert_consumption(
        &transaction,
        &NewConsumption {
            stock_id: batch.id,
            visit_id: input.visit_id,
            patient_name: if input.visit_id.is_some() {
                None
            } else {
                patient_name.as_deref()
            },
            qty: input.qty,
            user_id: actor.id,
            reason: &input.reason,
            notes: notes.as_deref(),
            visit_charge_id: charge_id,
        },
    )?;
    let whom = input
        .visit_id
        .map(|id| format!("visit {id}"))
        .or(patient_name)
        .unwrap_or_default();
    audit_service::record_in(
        &transaction,
        "trolley.consume",
        "trolley_consumption",
        Some(&consumption_id.to_string()),
        &format!(
            "{} x{} from batch {} for {whom} ({})",
            batch.item_name, input.qty, batch.batch_no, input.reason
        ),
        Some(actor.name),
    )?;
    let item = load_item(&transaction, batch.trolley_item_id)?;
    transaction.commit()?;
    Ok(ConsumeResult {
        consumption_id,
        visit_charge_id: charge_id,
        charge_paise,
        item,
    })
}
