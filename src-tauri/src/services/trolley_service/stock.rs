//! Restock from the main pharmacy: the only way stock reaches the trolley.
//! Consumption and disposal are in `usage`.

use std::path::Path;

use chrono::NaiveDate;

use super::{iso, load_item, today, Actor};
use crate::db::{
    self,
    repositories::{
        pharmacy_repo, trolley_batch_repo,
        trolley_stock_repo::{self, NewRestock},
    },
};
use crate::errors::AppError;
use crate::models::pharmacy::CreatePharmacyMovement;
use crate::models::trolley::{RestockTrolley, TrolleyItem};
use crate::services::{audit_service, pharmacy_service};

pub(super) fn domain(code: &'static str, message: String) -> AppError {
    AppError::Domain { code, message }
}

pub(super) fn check_qty(qty: i64) -> Result<(), AppError> {
    if !(1..=1000).contains(&qty) {
        return Err(AppError::Validation("quantity must be 1-1000".into()));
    }
    Ok(())
}

pub(super) fn optional_text(
    value: Option<&str>,
    max: usize,
    label: &str,
) -> Result<Option<String>, AppError> {
    let value = value.map(str::trim).filter(|text| !text.is_empty());
    if value.is_some_and(|text| text.chars().count() > max) {
        return Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )));
    }
    Ok(value.map(str::to_owned))
}

/// Moves stock from a main-pharmacy item onto the trolley as one batch.
/// The pharmacy side goes through the existing movement path (an adjustment).
pub fn restock(
    db_path: &Path,
    input: RestockTrolley,
    actor: Actor<'_>,
) -> Result<TrolleyItem, AppError> {
    check_qty(input.qty)?;
    let batch_no = optional_text(Some(&input.batch_no), 50, "batch number")?
        .ok_or_else(|| AppError::Validation("batch number is required".into()))?;
    let expiry = NaiveDate::parse_from_str(input.expiry_on.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::Validation("expiry date must be YYYY-MM-DD".into()))?;
    if expiry <= today() {
        return Err(domain(
            "EXPIRY_NOT_FUTURE",
            "Expiry date must be in the future".into(),
        ));
    }
    let expiry_on = iso(expiry);
    let notes = optional_text(input.notes.as_deref(), 300, "notes")?;

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    crate::services::shift_service::require_active_session_named(&transaction, actor.name)?;
    let item = load_item(&transaction, input.trolley_item_id)?;
    if !item.active {
        return Err(domain(
            "TROLLEY_ITEM_INACTIVE",
            format!("{} is no longer on the trolley list", item.name),
        ));
    }
    let source = pharmacy_repo::find_item(&transaction, input.source_pharmacy_item_id)?
        .ok_or_else(|| {
            AppError::NotFound(format!("pharmacy item {}", input.source_pharmacy_item_id))
        })?;
    if source.stock_qty < input.qty {
        return Err(domain(
            "INSUFFICIENT_STOCK",
            format!(
                "Main pharmacy has only {} {} of {}",
                source.stock_qty, source.unit, source.name
            ),
        ));
    }
    let existing = trolley_batch_repo::find_batch_by_no(&transaction, item.id, &batch_no)?;
    if let Some((_, stored_expiry)) = existing.as_ref().filter(|(_, stored)| *stored != expiry_on) {
        return Err(domain(
            "BATCH_EXPIRY_MISMATCH",
            format!("Batch {batch_no} is already on the trolley with expiry {stored_expiry}"),
        ));
    }

    let movement = pharmacy_service::record_movement_in(
        &transaction,
        CreatePharmacyMovement {
            item_id: source.id,
            kind: "adjustment".into(),
            qty_change: -input.qty,
            unit_price_paise: 0,
            visit_id: None,
            supplier: None,
            reason: Some(format!("trolley-restock: {} batch {batch_no}", item.name)),
        },
        actor.name,
    )?;
    let stock_id = match existing {
        Some((stock_id, _)) => {
            trolley_stock_repo::add_to_batch(
                &transaction,
                stock_id,
                input.qty,
                source.id,
                actor.id,
            )?;
            stock_id
        }
        None => trolley_stock_repo::insert_batch(
            &transaction,
            item.id,
            &batch_no,
            &expiry_on,
            input.qty,
            source.id,
            actor.id,
        )?,
    };
    let restock_id = trolley_stock_repo::insert_restock(
        &transaction,
        &NewRestock {
            stock_id,
            qty: input.qty,
            pharmacy_item_id: source.id,
            pharmacy_batch_no: source.batch_no.as_deref(),
            pharmacy_movement_id: movement.id,
            user_id: actor.id,
            notes: notes.as_deref(),
        },
    )?;
    audit_service::record_in(
        &transaction,
        "trolley.restock",
        "trolley_restock",
        Some(&restock_id.to_string()),
        &format!(
            "Restocked {} x{} (batch {batch_no}, exp {expiry_on}) from pharmacy item {}",
            item.name, input.qty, source.name
        ),
        Some(actor.name),
    )?;
    let item = load_item(&transaction, item.id)?;
    transaction.commit()?;
    Ok(item)
}
