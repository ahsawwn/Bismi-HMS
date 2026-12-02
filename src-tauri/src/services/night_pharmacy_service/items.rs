//! The night list: which main-pharmacy items are kept at night, at what par
//! and price. Items are deactivated, never deleted (cycles refer to them).

use std::path::Path;

use rusqlite::Connection;

use super::{day, domain, now};
use crate::db::{
    self,
    repositories::{night_item_repo, pharmacy_repo},
};
use crate::errors::AppError;
use crate::models::night_pharmacy::{NightItem, SaveNightItem};
use crate::services::audit_service;

fn clean(value: Option<String>, max: usize, label: &str) -> Result<Option<String>, AppError> {
    let value = value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty());
    if value
        .as_ref()
        .is_some_and(|text| text.chars().count() > max)
    {
        return Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )));
    }
    Ok(value)
}

fn validate(
    connection: &Connection,
    id: i64,
    input: SaveNightItem,
) -> Result<SaveNightItem, AppError> {
    let name = clean(Some(input.name), 100, "name")?
        .ok_or_else(|| AppError::Validation("name is required".into()))?;
    let unit = clean(Some(input.unit), 20, "unit")?.unwrap_or_else(|| "pcs".into());
    if !(0..=1000).contains(&input.reorder_par) || !(1..=1000).contains(&input.max_par) {
        return Err(AppError::Validation(
            "par levels must be 0-1000 (max at least 1)".into(),
        ));
    }
    if input.reorder_par > input.max_par {
        return Err(AppError::Validation(
            "night par cannot exceed the maximum".into(),
        ));
    }
    if !(0..=10_000_000).contains(&input.sale_price_paise) {
        return Err(AppError::Validation(
            "sale price must be 0-100000 rupees".into(),
        ));
    }
    if pharmacy_repo::find_item(connection, input.pharmacy_item_id)?.is_none() {
        return Err(AppError::NotFound(format!(
            "pharmacy item {}",
            input.pharmacy_item_id
        )));
    }
    if let Some(other) = night_item_repo::conflict(connection, id, &name, input.pharmacy_item_id)? {
        return Err(domain(
            "NIGHT_ITEM_EXISTS",
            format!("{other} already uses this name or main pharmacy item"),
        ));
    }
    Ok(SaveNightItem {
        name,
        unit,
        generic_name: clean(input.generic_name, 100, "generic name")?,
        form: clean(input.form, 30, "form")?,
        strength: clean(input.strength, 30, "strength")?,
        ..input
    })
}

fn load(connection: &Connection, id: i64) -> Result<NightItem, AppError> {
    night_item_repo::find(connection, &day(now()), id)?
        .ok_or_else(|| AppError::NotFound(format!("night item {id}")))
}

pub fn create_item(
    db_path: &Path,
    input: SaveNightItem,
    actor: &str,
) -> Result<NightItem, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let input = validate(&transaction, 0, input)?;
    let id = night_item_repo::insert(&transaction, &input)?;
    audit_service::record_in(
        &transaction,
        "night_pharmacy.item_create",
        "night_pharmacy_item",
        Some(&id.to_string()),
        &format!(
            "Added {} to the night list (par {})",
            input.name, input.reorder_par
        ),
        Some(actor),
    )?;
    let item = load(&transaction, id)?;
    transaction.commit()?;
    Ok(item)
}

pub fn update_item(
    db_path: &Path,
    id: i64,
    input: SaveNightItem,
    actor: &str,
) -> Result<NightItem, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    load(&transaction, id)?;
    let input = validate(&transaction, id, input)?;
    night_item_repo::update(&transaction, id, &input)?;
    audit_service::record_in(
        &transaction,
        "night_pharmacy.item_update",
        "night_pharmacy_item",
        Some(&id.to_string()),
        &format!(
            "Updated night item {} (par {}/{}, {} paisa, {})",
            input.name,
            input.reorder_par,
            input.max_par,
            input.sale_price_paise,
            if input.active { "active" } else { "inactive" }
        ),
        Some(actor),
    )?;
    let item = load(&transaction, id)?;
    transaction.commit()?;
    Ok(item)
}

/// "Copy from main pharmacy": adds each chosen main item with its own name,
/// form, strength, unit and sale price, at the default par (10, max 20).
pub fn import_items(
    db_path: &Path,
    pharmacy_item_ids: Vec<i64>,
    actor: &str,
) -> Result<i64, AppError> {
    if pharmacy_item_ids.is_empty() || pharmacy_item_ids.len() > 200 {
        return Err(AppError::Validation("choose 1-200 items".into()));
    }
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let mut added = 0;
    for id in pharmacy_item_ids {
        let source = pharmacy_repo::find_item(&transaction, id)?
            .ok_or_else(|| AppError::NotFound(format!("pharmacy item {id}")))?;
        if night_item_repo::conflict(&transaction, 0, &source.name, id)?.is_some() {
            continue;
        }
        let input = validate(
            &transaction,
            0,
            SaveNightItem {
                pharmacy_item_id: id,
                name: source.name,
                generic_name: None,
                form: source.form,
                strength: source.strength,
                unit: source.unit,
                reorder_par: 10,
                max_par: 20,
                sale_price_paise: source.sale_price_paise,
                active: true,
            },
        )?;
        night_item_repo::insert(&transaction, &input)?;
        added += 1;
    }
    audit_service::record_in(
        &transaction,
        "night_pharmacy.item_import",
        "night_pharmacy_item",
        None,
        &format!("Copied {added} item(s) from the main pharmacy to the night list"),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(added)
}
