//! Trolley par list: create, edit, deactivate. Stock is never edited here.

use std::path::Path;

use rusqlite::Connection;

use super::load_item;
use crate::db::{self, repositories::trolley_repo};
use crate::errors::AppError;
use crate::models::trolley::{SaveTrolleyItem, TrolleyItem, TROLLEY_FORMS};
use crate::services::audit_service;

pub fn create_item(
    db_path: &Path,
    input: SaveTrolleyItem,
    actor: &str,
) -> Result<TrolleyItem, AppError> {
    let input = clean_item(input)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    ensure_name_free(&transaction, &input.name, 0)?;
    let id = trolley_repo::insert_item(&transaction, &input)?;
    audit_service::record_in(
        &transaction,
        "trolley.item_create",
        "trolley_item",
        Some(&id.to_string()),
        &format!("Added {} to the emergency trolley", input.name),
        Some(actor),
    )?;
    let item = load_item(&transaction, id)?;
    transaction.commit()?;
    Ok(item)
}

pub fn update_item(
    db_path: &Path,
    id: i64,
    input: SaveTrolleyItem,
    actor: &str,
) -> Result<TrolleyItem, AppError> {
    let input = clean_item(input)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    ensure_name_free(&transaction, &input.name, id)?;
    if !trolley_repo::update_item(&transaction, id, &input)? {
        return Err(AppError::NotFound(format!("trolley item {id}")));
    }
    audit_service::record_in(
        &transaction,
        "trolley.item_update",
        "trolley_item",
        Some(&id.to_string()),
        &format!("Updated trolley item {}", input.name),
        Some(actor),
    )?;
    let item = load_item(&transaction, id)?;
    transaction.commit()?;
    Ok(item)
}

/// Takes an item off the par list. Its batches stay and can still be used or disposed.
pub fn deactivate_item(db_path: &Path, id: i64, actor: &str) -> Result<TrolleyItem, AppError> {
    let connection = db::open(db_path)?;
    let item = load_item(&connection, id)?;
    drop(connection);
    let input = SaveTrolleyItem {
        name: item.name,
        generic_name: item.generic_name,
        form: item.form,
        strength: item.strength,
        unit: item.unit,
        min_qty: item.min_qty,
        max_qty: item.max_qty,
        active: false,
    };
    update_item(db_path, id, input, actor)
}

fn ensure_name_free(connection: &Connection, name: &str, except: i64) -> Result<(), AppError> {
    if trolley_repo::name_taken(connection, name, except)? {
        return Err(AppError::Domain {
            code: "TROLLEY_ITEM_EXISTS",
            message: format!("{name} is already on the trolley list"),
        });
    }
    Ok(())
}

fn clean_text(value: Option<String>, max: usize, label: &str) -> Result<Option<String>, AppError> {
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

fn clean_item(input: SaveTrolleyItem) -> Result<SaveTrolleyItem, AppError> {
    let name = clean_text(Some(input.name), 100, "name")?
        .ok_or_else(|| AppError::Validation("name is required".into()))?;
    let unit = clean_text(Some(input.unit), 20, "unit")?
        .ok_or_else(|| AppError::Validation("unit is required".into()))?;
    let form = clean_text(input.form, 20, "form")?.map(|form| form.to_lowercase());
    if form
        .as_deref()
        .is_some_and(|form| !TROLLEY_FORMS.contains(&form))
    {
        return Err(AppError::Validation(format!(
            "form must be one of {}",
            TROLLEY_FORMS.join(", ")
        )));
    }
    if !(0..=1000).contains(&input.min_qty) || !(1..=1000).contains(&input.max_qty) {
        return Err(AppError::Validation(
            "minimum must be 0-1000 and par level 1-1000".into(),
        ));
    }
    if input.min_qty > input.max_qty {
        return Err(AppError::Validation(
            "minimum cannot be above the par level".into(),
        ));
    }
    Ok(SaveTrolleyItem {
        name,
        generic_name: clean_text(input.generic_name, 100, "generic name")?,
        form,
        strength: clean_text(input.strength, 50, "strength")?,
        unit,
        min_qty: input.min_qty,
        max_qty: input.max_qty,
        active: input.active,
    })
}
