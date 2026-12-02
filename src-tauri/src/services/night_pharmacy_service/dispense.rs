//! Dispensing from the open cycle (oldest expiry first) and disposing of an
//! expired batch. A visit gets one pharmacy charge per item (paid at once when a
//! method is given); a walk-in gets one income row for the whole sale.

use std::path::Path;

use chrono::{Local, NaiveDateTime};
use rusqlite::Connection;

use super::{day, domain, now, require_open, stamp, Actor, Schedule};
use crate::db::{
    self,
    repositories::{
        daily_record_repo, income_repo, night_cycle_repo, night_item_repo,
        night_stock_repo::{self, NewMovement},
        shift_repo,
    },
};
use crate::errors::AppError;
use crate::models::income::CreateIncome;
use crate::models::night_pharmacy::{
    DispenseNight, DispenseResult, NightBatch, NightCycle, NightItem, DISPENSE,
};
use crate::models::visit::CreateVisitCharge;
use crate::services::{audit_service, visit_service};

/// One planned line: the item, the quantity and the batches it comes from.
type Planned = (NightItem, i64, Vec<(NightBatch, i64)>);

const WALK_IN_METHODS: [&str; 3] = ["cash", "bank", "online"];

pub(super) fn text(
    value: Option<&str>,
    max: usize,
    label: &str,
) -> Result<Option<String>, AppError> {
    let value = value.map(str::trim).filter(|t| !t.is_empty());
    if value.is_some_and(|t| t.chars().count() > max) {
        return Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )));
    }
    Ok(value.map(str::to_owned))
}

/// Refuses when there is no open cycle, or when the main pharmacy is open and
/// the cycle was not forced by an admin. Called before every dispense.
fn dispensing_cycle(connection: &Connection, at: NaiveDateTime) -> Result<NightCycle, AppError> {
    let cycle = require_open(connection)?;
    let schedule = Schedule::load(connection)?;
    if !schedule.in_night(at) && !cycle.opened_forced {
        return Err(domain(
            "MAIN_PHARMACY_OPEN",
            format!(
                "The main pharmacy is open until {} — dispense there, or close the night cycle",
                schedule.open.format("%H:%M")
            ),
        ));
    }
    Ok(cycle)
}

pub fn dispense(
    db_path: &Path,
    input: DispenseNight,
    actor: Actor<'_>,
) -> Result<DispenseResult, AppError> {
    dispense_at(db_path, input, actor, now())
}

pub fn dispense_at(
    db_path: &Path,
    input: DispenseNight,
    actor: Actor<'_>,
    at: NaiveDateTime,
) -> Result<DispenseResult, AppError> {
    if input.items.is_empty() || input.items.len() > 20 {
        return Err(AppError::Validation("dispense 1-20 items at a time".into()));
    }
    if input
        .items
        .iter()
        .any(|line| !(1..=1000).contains(&line.qty))
    {
        return Err(AppError::Validation("quantity must be 1-1000".into()));
    }
    let notes = text(input.notes.as_deref(), 300, "notes")?;
    let patient = text(input.patient_name.as_deref(), 100, "patient name")?;
    let method = text(input.payment_method.as_deref(), 20, "payment method")?;
    if input.visit_id.is_none() {
        if patient.is_none() {
            return Err(AppError::Validation(
                "patient name is required for a walk-in".into(),
            ));
        }
        if method
            .as_deref()
            .is_some_and(|m| !WALK_IN_METHODS.contains(&m))
        {
            return Err(AppError::Validation(
                "walk-in payment must be cash, bank or online".into(),
            ));
        }
    }
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    crate::services::shift_service::require_active_session_named(&transaction, actor.name)?;
    let cycle = dispensing_cycle(&transaction, at)?;
    let today = day(at);
    let created_at = stamp(at);

    // Plan every take first so nothing is written when one line cannot be filled.
    let mut plan = Vec::new();
    for line in &input.items {
        let item = night_item_repo::find(&transaction, &today, line.night_item_id)?
            .ok_or_else(|| AppError::NotFound(format!("night item {}", line.night_item_id)))?;
        let batches = night_stock_repo::list(&transaction, &today, cycle.id, Some(item.id))?;
        let takes = allocate(&batches, line.qty, line.night_stock_id, &item.name)?;
        plan.push((item, line.qty, takes));
    }
    let total: i64 = plan
        .iter()
        .map(|(item, qty, _)| item.sale_price_paise * qty)
        .sum();

    let mut charge_ids = Vec::new();
    let mut income_id = None;
    if input.visit_id.is_none() && total > 0 {
        income_id = Some(walk_in_income(
            &transaction,
            &plan,
            total,
            method.as_deref(),
            actor,
        )?);
    }
    let mut movement_ids = Vec::new();
    for (item, qty, takes) in &plan {
        let charge_id = match input.visit_id {
            Some(visit_id) => {
                let charge = visit_service::add_charge_in(
                    &transaction,
                    CreateVisitCharge {
                        visit_id,
                        category: "pharmacy".into(),
                        description: format!(
                            "Night pharmacy: {}{}",
                            item.name,
                            if *qty > 1 {
                                format!(" x{qty}")
                            } else {
                                String::new()
                            }
                        ),
                        amount_paise: item.sale_price_paise * qty,
                        paid_method: method.clone(),
                        paid_reference: None,
                    },
                    actor.name,
                )?;
                charge_ids.push(charge.id);
                Some(charge.id)
            }
            None => None,
        };
        for (batch, take) in takes {
            night_stock_repo::take(&transaction, batch.id, *take, None)?;
            movement_ids.push(night_stock_repo::insert_movement(
                &transaction,
                &NewMovement {
                    cycle_id: cycle.id,
                    item_id: item.id,
                    stock_id: Some(batch.id),
                    kind: DISPENSE,
                    qty: *take,
                    unit_price_paise: item.sale_price_paise,
                    visit_id: input.visit_id,
                    visit_charge_id: charge_id,
                    income_id,
                    patient_name: if input.visit_id.is_some() {
                        None
                    } else {
                        patient.as_deref()
                    },
                    payment_method: method.as_deref(),
                    pharmacy_movement_id: None,
                    notes: notes.as_deref(),
                    created_at: &created_at,
                    user_id: actor.id,
                },
            )?);
        }
    }
    night_cycle_repo::add_total(&transaction, cycle.id, DISPENSE, total)?;
    let whom = input
        .visit_id
        .map(|id| format!("visit {id}"))
        .or(patient)
        .unwrap_or_default();
    audit_service::record_in(
        &transaction,
        "night_pharmacy.dispense",
        "night_pharmacy_cycle",
        Some(&cycle.id.to_string()),
        &format!(
            "Dispensed {} line(s) for {total} paisa to {whom}",
            plan.len()
        ),
        Some(actor.name),
    )?;
    transaction.commit()?;
    Ok(DispenseResult {
        cycle_id: cycle.id,
        movement_ids,
        total_paise: total,
        visit_charge_ids: charge_ids,
        income_id,
    })
}

/// FEFO across usable batches, or one chosen batch. Expired batches are never
/// dispensed: they are skipped (FEFO) or refused (chosen).
fn allocate(
    batches: &[NightBatch],
    qty: i64,
    chosen: Option<i64>,
    name: &str,
) -> Result<Vec<(NightBatch, i64)>, AppError> {
    if let Some(id) = chosen {
        let batch = batches.iter().find(|b| b.id == id).ok_or_else(|| {
            AppError::NotFound(format!("night batch {id} of {name} in this cycle"))
        })?;
        if batch.expired {
            return Err(domain(
                "BATCH_EXPIRED",
                format!(
                    "Batch {} of {name} has expired — dispose of it instead",
                    batch.batch_no
                ),
            ));
        }
        if batch.qty_remaining < qty {
            return Err(domain(
                "INSUFFICIENT_STOCK",
                format!(
                    "Only {} left in batch {} of {name}",
                    batch.qty_remaining, batch.batch_no
                ),
            ));
        }
        return Ok(vec![(batch.clone(), qty)]);
    }
    let usable: i64 = batches
        .iter()
        .filter(|b| !b.expired)
        .map(|b| b.qty_remaining)
        .sum();
    if usable < qty {
        let expired: i64 = batches
            .iter()
            .filter(|b| b.expired)
            .map(|b| b.qty_remaining)
            .sum();
        let note = if expired > 0 {
            format!(" ({expired} more expired — dispose of them)")
        } else {
            String::new()
        };
        return Err(domain(
            "INSUFFICIENT_STOCK",
            format!("Only {usable} {name} left tonight{note}"),
        ));
    }
    let mut left = qty;
    let mut takes = Vec::new();
    for batch in batches.iter().filter(|b| !b.expired && b.qty_remaining > 0) {
        let take = left.min(batch.qty_remaining);
        takes.push((batch.clone(), take));
        left -= take;
        if left == 0 {
            break;
        }
    }
    Ok(takes)
}

fn walk_in_income(
    connection: &Connection,
    plan: &[Planned],
    total: i64,
    method: Option<&str>,
    actor: Actor<'_>,
) -> Result<i64, AppError> {
    let business_date = shift_repo::open_business_date(connection)?
        .unwrap_or_else(|| Local::now().format("%Y-%m-%d").to_string());
    daily_record_repo::assert_not_finalized(connection, &business_date)?;
    let names: Vec<String> = plan
        .iter()
        .map(|(item, qty, _)| format!("{} x{qty}", item.name))
        .collect();
    let mut description = format!("Night pharmacy: {}", names.join(", "));
    description.truncate(
        description
            .char_indices()
            .nth(200)
            .map_or(description.len(), |(i, _)| i),
    );
    let income = income_repo::create(
        connection,
        &CreateIncome {
            source: "pharmacy".into(),
            description,
            amount_paise: total,
            payment_method: method.unwrap_or("cash").into(),
            received_on: business_date.clone(),
        },
    )?;
    audit_service::record_in(
        connection,
        "income.create",
        "income",
        Some(&income.id.to_string()),
        &format!("Night pharmacy sale for {total} paisa on {business_date}"),
        Some(actor.name),
    )?;
    Ok(income.id)
}
