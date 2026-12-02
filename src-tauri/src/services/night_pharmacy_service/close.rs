//! Closing a cycle: every batch with stock left either goes back to its main
//! pharmacy item (a `return` movement) or, when expired, is discarded. Nothing
//! that has not expired is ever discarded here.

use std::path::Path;

use chrono::NaiveDateTime;
use rusqlite::Connection;

use super::{day, domain, load_cycle, now, require_open, stamp, Actor, Schedule};
use crate::db::{
    self,
    repositories::{
        night_cycle_repo, night_item_repo,
        night_stock_repo::{self, NewMovement},
    },
};
use crate::errors::AppError;
use crate::models::night_pharmacy::{CycleOutcome, NightBatch, DISCARD, RETURN};
use crate::models::pharmacy::CreatePharmacyMovement;
use crate::services::{audit_service, pharmacy_service};

/// `forced`: an admin closing outside 07:30–08:30. `scheduled`: the worker.
pub fn close_cycle(
    db_path: &Path,
    actor: Actor<'_>,
    forced: bool,
    notes: Option<String>,
) -> Result<CycleOutcome, AppError> {
    close_cycle_at(db_path, actor, forced, false, notes, now())
}

pub fn close_cycle_at(
    db_path: &Path,
    actor: Actor<'_>,
    forced: bool,
    scheduled: bool,
    notes: Option<String>,
    at: NaiveDateTime,
) -> Result<CycleOutcome, AppError> {
    let notes = notes
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty());
    if notes
        .as_ref()
        .is_some_and(|text| text.chars().count() > 500)
    {
        return Err(AppError::Validation(
            "notes must be at most 500 characters".into(),
        ));
    }
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let schedule = Schedule::load(&transaction)?;
    let cycle = require_open(&transaction)?;
    let due = schedule.due_close(&cycle.business_date)?;
    if !forced && !scheduled && !schedule.in_close_window(at) && at < due {
        return Err(domain(
            "OUTSIDE_NIGHT_WINDOW",
            format!(
                "A night cycle closes between 30 minutes either side of {} — ask an admin to force it",
                schedule.close.format("%H:%M")
            ),
        ));
    }
    let mut warnings = Vec::new();
    if at < due - chrono::Duration::minutes(30) {
        warnings.push(format!(
            "Closed early at {} — the night pharmacy has no stock until the next cycle",
            at.format("%H:%M")
        ));
    }
    let closed_at = stamp(at);
    let today = day(at);
    let (mut returned, mut discarded) = (0, 0);
    for batch in night_stock_repo::list(&transaction, &today, cycle.id, None)? {
        if batch.qty_remaining == 0 {
            continue;
        }
        let item = night_item_repo::find(&transaction, &today, batch.night_item_id)?
            .ok_or_else(|| AppError::NotFound(format!("night item {}", batch.night_item_id)))?;
        let price = item.sale_price_paise;
        if batch.expired {
            settle(
                &transaction,
                &batch,
                DISCARD,
                price,
                None,
                &closed_at,
                actor,
            )?;
            discarded += batch.qty_remaining;
            warnings.push(format!(
                "{}: {} expired (batch {}, exp {}) discarded",
                batch.item_name, batch.qty_remaining, batch.batch_no, batch.expiry_on
            ));
        } else {
            let movement = give_back(&transaction, cycle.id, &batch, actor)?;
            settle(
                &transaction,
                &batch,
                RETURN,
                price,
                Some(movement),
                &closed_at,
                actor,
            )?;
            returned += batch.qty_remaining;
        }
    }
    night_cycle_repo::close(
        &transaction,
        cycle.id,
        &closed_at,
        actor.id,
        forced,
        notes.as_deref(),
    )?;
    audit_service::record_in(
        &transaction,
        "night_pharmacy.close",
        "night_pharmacy_cycle",
        Some(&cycle.id.to_string()),
        &format!(
            "Closed night cycle {}: {returned} returned, {discarded} discarded{}",
            cycle.business_date,
            if forced { " (forced)" } else { "" }
        ),
        Some(actor.name),
    )?;
    let cycle = load_cycle(&transaction, cycle.id)?;
    transaction.commit()?;
    Ok(CycleOutcome { cycle, warnings })
}

/// Adds the batch's remainder back to its main item.
fn give_back(
    connection: &Connection,
    cycle_id: i64,
    batch: &NightBatch,
    actor: Actor<'_>,
) -> Result<i64, AppError> {
    let source = batch.source_pharmacy_item_id.ok_or_else(|| {
        domain(
            "NIGHT_RETURN_FAILED",
            format!("Batch {} has no main pharmacy item", batch.batch_no),
        )
    })?;
    let movement = pharmacy_service::record_movement_in(
        connection,
        CreatePharmacyMovement {
            item_id: source,
            kind: "return".into(),
            qty_change: batch.qty_remaining,
            unit_price_paise: 0,
            visit_id: None,
            supplier: None,
            reason: Some(format!(
                "night return: cycle {cycle_id} {} batch {} exp {}",
                batch.item_name, batch.batch_no, batch.expiry_on
            )),
        },
        actor.name,
    )
    .map_err(|error| match error {
        AppError::Validation(message) => domain(
            "NIGHT_RETURN_FAILED",
            format!(
                "Cannot return {} to the main pharmacy: {message}",
                batch.item_name
            ),
        ),
        other => other,
    })?;
    Ok(movement.id)
}

fn settle(
    connection: &Connection,
    batch: &NightBatch,
    kind: &str,
    price: i64,
    pharmacy_movement_id: Option<i64>,
    at: &str,
    actor: Actor<'_>,
) -> Result<(), AppError> {
    let column = if kind == RETURN {
        "returned_qty"
    } else {
        "discarded_qty"
    };
    night_stock_repo::take(connection, batch.id, batch.qty_remaining, Some(column))?;
    night_stock_repo::insert_movement(
        connection,
        &NewMovement {
            cycle_id: batch.cycle_id,
            item_id: batch.night_item_id,
            stock_id: Some(batch.id),
            kind,
            qty: batch.qty_remaining,
            unit_price_paise: price,
            visit_id: None,
            visit_charge_id: None,
            income_id: None,
            patient_name: None,
            payment_method: None,
            pharmacy_movement_id,
            notes: (kind == DISCARD).then_some("expired at close"),
            created_at: at,
            user_id: actor.id,
        },
    )?;
    night_cycle_repo::add_total(
        connection,
        batch.cycle_id,
        kind,
        batch.qty_remaining * price,
    )
}
