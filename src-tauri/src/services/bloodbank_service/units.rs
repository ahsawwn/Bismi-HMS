//! Stock: receiving units from external banks, discard/return, expiry and the
//! dashboard reads.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use chrono::{Duration, NaiveDate};

use super::{clean, compat, domain, ensure_enabled, iso, load_settings, present, requests, today};
use crate::db::{
    self,
    repositories::{blood_request_repo, blood_unit_repo, cross_match_repo},
};
use crate::errors::AppError;
use crate::models::bloodbank::{
    BloodDashboard, BloodUnit, InventoryCell, LowStock, ReceiveUnitsInput, UnitFilter,
};
use crate::models::user::SessionUser;
use crate::services::audit_service;

const MAX_UNITS_PER_RECEIPT: usize = 100;

fn parse_date(value: &str, field: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::Validation(format!("{field} must be a date (YYYY-MM-DD)")))
}

pub fn receive_units(
    db_path: &Path,
    actor: &SessionUser,
    input: ReceiveUnitsInput,
) -> Result<Vec<BloodUnit>, AppError> {
    if input.units.is_empty() || input.units.len() > MAX_UNITS_PER_RECEIPT {
        return Err(AppError::Validation(format!("Receive 1-{MAX_UNITS_PER_RECEIPT} units at a time")));
    }
    let mut connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    let today = today();
    let source = clean(input.source_blood_bank.as_deref());
    let source_ref = clean(input.source_ref.as_deref());
    let mut seen = HashSet::new();
    let mut expiries = Vec::with_capacity(input.units.len());
    for unit in &input.units {
        let bag = unit.bag_number.trim();
        if bag.is_empty() || bag.len() > 60 {
            return Err(AppError::Validation("Every unit needs a bag number (up to 60 characters)".into()));
        }
        if !seen.insert(bag.to_uppercase()) || blood_unit_repo::bag_exists(&connection, bag)? {
            return Err(domain("BAG_EXISTS", format!("Bag {bag} is already recorded")));
        }
        compat::ensure_group(&unit.blood_group)?;
        compat::ensure_component(&unit.component)?;
        if unit.cost_paise.is_some_and(|cost| cost < 0) {
            return Err(AppError::Validation(format!("Bag {bag}: cost cannot be negative")));
        }
        let collected = parse_date(&unit.collected_on, "Collection date")?;
        if collected > today {
            return Err(AppError::Validation(format!("Bag {bag}: collection date is in the future")));
        }
        let longest = collected + Duration::days(compat::shelf_life_days(&unit.component)?);
        let expiry = match unit.expiry_on.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
            Some(text) => parse_date(text, "Expiry date")?,
            None => longest,
        };
        if expiry < collected || expiry > longest {
            return Err(AppError::Validation(format!(
                "Bag {bag}: expiry must fall between collection and {} ({} shelf life)",
                iso(longest),
                compat::component_label(&unit.component)
            )));
        }
        if expiry < today {
            return Err(domain("UNIT_EXPIRED", format!("Bag {bag} expired on {}", iso(expiry))));
        }
        expiries.push(iso(expiry));
    }

    let transaction = connection.transaction()?;
    let mut ids = Vec::new();
    for (unit, expiry) in input.units.iter().zip(&expiries) {
        ids.push(blood_unit_repo::insert(
            &transaction,
            &blood_unit_repo::NewUnit {
                unit,
                expiry_on: expiry,
                source_blood_bank: source.as_deref(),
                source_ref: source_ref.as_deref(),
                received_by: actor.id,
            },
        )?);
    }
    audit_service::record_in(
        &transaction,
        "bloodbank.receive",
        "blood_unit",
        ids.first().map(ToString::to_string).as_deref(),
        &format!(
            "Received {} blood unit(s) from {}",
            ids.len(),
            source.as_deref().unwrap_or("an external source")
        ),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    let mut units = Vec::new();
    for id in ids {
        if let Some(unit) = blood_unit_repo::find(&connection, id)? {
            units.push(present(unit, Some(actor)));
        }
    }
    Ok(units)
}

pub fn list_units(db_path: &Path, actor: &SessionUser, filter: UnitFilter) -> Result<Vec<BloodUnit>, AppError> {
    let connection = db::open(db_path)?;
    Ok(blood_unit_repo::list(&connection, &filter)?
        .into_iter()
        .map(|unit| present(unit, Some(actor)))
        .collect())
}

fn move_out(
    db_path: &Path,
    actor: &SessionUser,
    unit_id: i64,
    to: &str,
    allowed_from: &[&str],
    reason: &str,
) -> Result<BloodUnit, AppError> {
    let reason = reason.trim();
    if reason.is_empty() || reason.chars().count() > 500 {
        return Err(AppError::Validation("A reason (up to 500 characters) is required".into()));
    }
    let mut connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    let unit = blood_unit_repo::find(&connection, unit_id)?
        .ok_or_else(|| AppError::NotFound(format!("blood unit {unit_id}")))?;
    if !allowed_from.contains(&unit.status.as_str()) {
        return Err(domain(
            "UNIT_NOT_IN_STOCK",
            format!("Bag {} is {}; cancel its request first or pick another unit", unit.bag_number, unit.status),
        ));
    }
    let transaction = connection.transaction()?;
    if !blood_unit_repo::set_status(&transaction, unit_id, &unit.status, to, Some(actor.id), Some(reason))? {
        return Err(domain("UNIT_CHANGED", "This unit changed meanwhile; reload and try again"));
    }
    audit_service::record_in(
        &transaction,
        &format!("bloodbank.unit.{to}"),
        "blood_unit",
        Some(&unit_id.to_string()),
        &format!("Bag {} {to}: {reason}", unit.bag_number),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    let unit = blood_unit_repo::find(&connection, unit_id)?
        .ok_or_else(|| AppError::InvariantViolated("unit disappeared".into()))?;
    Ok(present(unit, Some(actor)))
}

pub fn discard_unit(db_path: &Path, actor: &SessionUser, unit_id: i64, reason: &str) -> Result<BloodUnit, AppError> {
    move_out(db_path, actor, unit_id, "discarded", &["available", "reserved", "expired"], reason)
}

pub fn return_unit(db_path: &Path, actor: &SessionUser, unit_id: i64, reason: &str) -> Result<BloodUnit, AppError> {
    move_out(db_path, actor, unit_id, "returned", &["available", "reserved", "expired"], reason)
}

/// Marks in-stock units past their expiry date as expired. A cross-matched
/// unit's cross-match is released and its request steps back. Returns the count.
pub fn expire_stale_units(db_path: &Path) -> Result<usize, AppError> {
    let mut connection = db::open(db_path)?;
    let stale = blood_unit_repo::stale_ids(&connection, &iso(today()))?;
    if stale.is_empty() {
        return Ok(0);
    }
    let transaction = connection.transaction()?;
    let mut expired = 0;
    for id in stale {
        let Some(unit) = blood_unit_repo::find(&transaction, id)? else { continue };
        if let Some(cross_match) = cross_match_repo::standing_for_unit(&transaction, id)? {
            if cross_match.transfusion_id.is_none() && cross_match.unit_status != "issued" {
                cross_match_repo::release(&transaction, cross_match.id)?;
                requests::refresh_status(&transaction, cross_match.blood_request_id)?;
            }
        }
        if blood_unit_repo::set_status(&transaction, id, &unit.status, "expired", None, Some("expired"))? {
            expired += 1;
        }
    }
    audit_service::record_in(
        &transaction,
        "bloodbank.expire",
        "blood_unit",
        None,
        &format!("{expired} blood unit(s) marked expired"),
        Some("system"),
    )?;
    transaction.commit()?;
    Ok(expired)
}

pub fn inventory_summary(db_path: &Path) -> Result<Vec<InventoryCell>, AppError> {
    blood_unit_repo::inventory(&db::open(db_path)?)
}

/// Per group: available whole blood + PRBC, listed when below the threshold.
pub fn low_stock_alerts(db_path: &Path) -> Result<Vec<LowStock>, AppError> {
    let connection = db::open(db_path)?;
    let threshold = load_settings(&connection)?.low_stock_threshold;
    low_stock(&blood_unit_repo::inventory(&connection)?, threshold)
}

fn low_stock(cells: &[InventoryCell], threshold: i64) -> Result<Vec<LowStock>, AppError> {
    let mut red_cells: HashMap<&str, i64> = HashMap::new();
    for cell in cells {
        if cell.status == "available" && matches!(cell.component.as_str(), "whole" | "prbc") {
            *red_cells.entry(cell.blood_group.as_str()).or_default() += cell.count;
        }
    }
    Ok(compat::BLOOD_GROUPS
        .iter()
        .map(|group| LowStock { blood_group: (*group).into(), available: *red_cells.get(group).unwrap_or(&0) })
        .filter(|row| row.available < threshold)
        .collect())
}

pub fn expiring_soon(db_path: &Path, actor: &SessionUser) -> Result<Vec<BloodUnit>, AppError> {
    let connection = db::open(db_path)?;
    let days = load_settings(&connection)?.expiry_warning_days;
    let today = today();
    Ok(blood_unit_repo::expiring(&connection, &iso(today), &iso(today + Duration::days(days)))?
        .into_iter()
        .map(|unit| present(unit, Some(actor)))
        .collect())
}

pub fn dashboard(db_path: &Path, actor: &SessionUser) -> Result<BloodDashboard, AppError> {
    let connection = db::open(db_path)?;
    let settings = load_settings(&connection)?;
    let inventory = blood_unit_repo::inventory(&connection)?;
    let (active_requests, urgent_requests) = blood_request_repo::open_counts(&connection)?;
    let since = super::local_midnight_utc();
    Ok(BloodDashboard {
        low_stock: low_stock(&inventory, settings.low_stock_threshold)?,
        inventory,
        expiring: expiring_soon(db_path, actor)?,
        active_requests,
        urgent_requests,
        received_today: blood_unit_repo::received_since(&connection, &since)?,
        issued_today: cross_match_repo::issued_since(&connection, &since)?,
        transfused_today: cross_match_repo::transfused_since(&connection, &since)?,
        settings,
    })
}
