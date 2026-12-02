//! Opening a cycle: for each active night item below its par, stock moves out
//! of the main pharmacy (an adjustment through `pharmacy_service`) into a night
//! batch carrying the main item's batch number and expiry.

use std::path::Path;

use chrono::{NaiveDate, NaiveDateTime};
use rusqlite::Connection;

use super::{day, domain, load_cycle, now, stamp, Actor, Schedule};
use crate::db::{
    self,
    repositories::{
        night_cycle_repo, night_item_repo,
        night_stock_repo::{self, NewBatch, NewMovement},
        pharmacy_repo,
    },
};
use crate::errors::AppError;
use crate::models::night_pharmacy::{CycleOutcome, NightItem, RESTOCK};
use crate::models::pharmacy::CreatePharmacyMovement;
use crate::services::{audit_service, pharmacy_service};

/// `forced`: an admin opening outside 22:30–23:30, or a second cycle the same night.
/// The worker passes `scheduled` (its own time check replaces the window).
pub fn open_cycle(
    db_path: &Path,
    actor: Actor<'_>,
    forced: bool,
    notes: Option<String>,
) -> Result<CycleOutcome, AppError> {
    open_cycle_at(db_path, actor, forced, false, notes, now())
}

pub fn open_cycle_at(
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
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let schedule = Schedule::load(&transaction)?;
    if let Some(open) = night_cycle_repo::open_cycle(&transaction)? {
        return Err(domain(
            "NIGHT_CYCLE_OPEN",
            format!(
                "The night cycle of {} is still open — close it first",
                open.business_date
            ),
        ));
    }
    let business_date = schedule.business_date(at).format("%Y-%m-%d").to_string();
    if !forced && !scheduled && !schedule.in_open_window(at) {
        return Err(domain(
            "OUTSIDE_NIGHT_WINDOW",
            format!(
                "A night cycle opens between 30 minutes either side of {} — ask an admin to force it",
                schedule.open.format("%H:%M")
            ),
        ));
    }
    if !forced && night_cycle_repo::ran_since(&transaction, &schedule.night_start(at))? {
        return Err(domain(
            "NIGHT_CYCLE_ALREADY_RAN",
            format!("Tonight's cycle ({business_date}) already ran"),
        ));
    }
    let mut warnings = Vec::new();
    if !schedule.in_night(at) {
        warnings.push(format!(
            "Opened at {} while the main pharmacy is normally open (until {})",
            at.format("%H:%M"),
            schedule.open.format("%H:%M")
        ));
    }
    let opened_at = stamp(at);
    let cycle_id = night_cycle_repo::insert(
        &transaction,
        &business_date,
        &opened_at,
        actor.id,
        forced,
        notes.as_deref(),
    )?;
    let today = at.date();
    for item in night_item_repo::list(&transaction, &day(at), true)? {
        if let Some(warning) =
            restock_item(&transaction, cycle_id, &item, today, &opened_at, actor)?
        {
            warnings.push(warning);
        }
    }
    audit_service::record_in(
        &transaction,
        "night_pharmacy.open",
        "night_pharmacy_cycle",
        Some(&cycle_id.to_string()),
        &format!(
            "Opened night cycle {business_date}{}",
            if forced { " (forced)" } else { "" }
        ),
        Some(actor.name),
    )?;
    let cycle = load_cycle(&transaction, cycle_id)?;
    transaction.commit()?;
    Ok(CycleOutcome { cycle, warnings })
}

/// Tops one item up to its par. Returns a warning when it could not be done in full.
fn restock_item(
    connection: &Connection,
    cycle_id: i64,
    item: &NightItem,
    today: NaiveDate,
    received_at: &str,
    actor: Actor<'_>,
) -> Result<Option<String>, AppError> {
    let need = item.reorder_par - night_stock_repo::remaining_for_item(connection, item.id)?;
    if need <= 0 {
        return Ok(None);
    }
    let Some(source) = pharmacy_repo::find_item(connection, item.pharmacy_item_id)? else {
        return Ok(Some(format!(
            "{}: main pharmacy item is missing",
            item.name
        )));
    };
    let skip = |why: &str| Ok(Some(format!("{}: not restocked — {why}", item.name)));
    if !source.active {
        return skip("main pharmacy item is inactive");
    }
    let Some(batch_no) = source
        .batch_no
        .as_deref()
        .map(str::trim)
        .filter(|b| !b.is_empty())
    else {
        return skip("main pharmacy item has no batch number");
    };
    let Some(expiry) = source
        .expiry_on
        .as_deref()
        .and_then(|text| NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d").ok())
    else {
        return skip("main pharmacy item has no expiry date");
    };
    if expiry < today {
        return skip("main pharmacy batch has expired");
    }
    if source.stock_qty <= 0 {
        return skip("main pharmacy has none in stock");
    }
    let qty = need.min(source.stock_qty);
    let expiry_on = expiry.format("%Y-%m-%d").to_string();
    let movement = pharmacy_service::record_movement_in(
        connection,
        CreatePharmacyMovement {
            item_id: source.id,
            kind: "adjustment".into(),
            qty_change: -qty,
            unit_price_paise: 0,
            visit_id: None,
            supplier: None,
            reason: Some(format!(
                "night-restock: cycle {cycle_id} {} batch {batch_no}",
                item.name
            )),
        },
        actor.name,
    )?;
    let stock_id = night_stock_repo::insert_batch(
        connection,
        &NewBatch {
            cycle_id,
            item_id: item.id,
            batch_no,
            expiry_on: &expiry_on,
            qty,
            source_pharmacy_item_id: source.id,
            received_at,
        },
    )?;
    night_stock_repo::insert_movement(
        connection,
        &NewMovement {
            cycle_id,
            item_id: item.id,
            stock_id: Some(stock_id),
            kind: RESTOCK,
            qty,
            unit_price_paise: item.sale_price_paise,
            visit_id: None,
            visit_charge_id: None,
            income_id: None,
            patient_name: None,
            payment_method: None,
            pharmacy_movement_id: Some(movement.id),
            notes: None,
            created_at: received_at,
            user_id: actor.id,
        },
    )?;
    night_cycle_repo::add_total(connection, cycle_id, RESTOCK, qty * item.sale_price_paise)?;
    Ok(if qty < need {
        Some(format!(
            "{}: only {qty} of {need} restocked — main pharmacy ran short",
            item.name
        ))
    } else if expiry == today {
        Some(format!(
            "{}: batch {batch_no} expires today and will be discarded at close",
            item.name
        ))
    } else {
        None
    })
}
