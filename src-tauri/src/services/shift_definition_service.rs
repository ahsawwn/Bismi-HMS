use std::path::Path;

use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{shift_definition_repo, shift_repo},
};
use crate::errors::AppError;
use crate::models::shift::{
    CreateShiftDefinition, ShiftDefinition, UpdateShiftDefinition,
};
use crate::services::{audit_service, shift_definition_rules as rules};

#[cfg(test)]
mod delete_tests;
#[cfg(test)]
mod shift_definition_tests;
#[cfg(test)]
mod shift_opening_tests;
#[cfg(test)]
mod test_support;

pub fn list(db_path: &Path) -> Result<Vec<ShiftDefinition>, AppError> {
    shift_definition_repo::all(&db::open(db_path)?, false)
}

/// Called inside the shift-open transaction so activation changes cannot race
/// a shift being opened against a definition that is being deactivated.
pub fn ensure_active(connection: &Connection, code: &str) -> Result<(), AppError> {
    rules::validate_code(code)?;
    if !shift_definition_repo::is_active(connection, code)? {
        return Err(AppError::Domain {
            code: "SHIFT_TYPE_NOT_AVAILABLE",
            message: format!("Shift type '{code}' is not available"),
        });
    }
    Ok(())
}

pub fn create(
    db_path: &Path,
    mut input: CreateShiftDefinition,
    actor: &str,
) -> Result<ShiftDefinition, AppError> {
    rules::validate_code(&input.code)?;
    rules::validate_label(&input.label)?;
    rules::validate_sort_order(input.sort_order)?;
    input.label = input.label.trim().to_owned();

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    if shift_definition_repo::find_by_code(&transaction, &input.code)?.is_some() {
        return Err(AppError::Domain {
            code: "SHIFT_DEFINITION_EXISTS",
            message: format!("Shift code '{}' already exists", input.code),
        });
    }
    let definition = shift_definition_repo::create(&transaction, &input)?;
    audit_service::record_in(
        &transaction,
        "shift_definition.created",
        "shift_definition",
        Some(&definition.id.to_string()),
        &format!("Created shift '{}' ({})", definition.label, definition.code),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(definition)
}

pub fn update(
    db_path: &Path,
    id: i64,
    mut input: UpdateShiftDefinition,
    actor: &str,
) -> Result<ShiftDefinition, AppError> {
    rules::require_id(id)?;
    rules::validate_label(&input.label)?;
    rules::validate_sort_order(input.sort_order)?;
    input.label = input.label.trim().to_owned();

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let existing = shift_definition_repo::find_by_id(&transaction, id)?
        .ok_or_else(|| AppError::NotFound(format!("shift definition {id}")))?;

    if !input.active {
        if shift_repo::active(&transaction)?
            .is_some_and(|shift| shift.shift_type == existing.code)
        {
            return Err(AppError::Domain {
                code: "SHIFT_DEFINITION_IN_USE",
                message: "Close the current shift before deactivating its type".into(),
            });
        }
        if existing.active && shift_definition_repo::active_count(&transaction)? <= 1 {
            return Err(AppError::Domain {
                code: "SHIFT_DEFINITION_LAST_ACTIVE",
                message: "At least one shift type must stay active".into(),
            });
        }
    }

    let definition = shift_definition_repo::update(&transaction, id, &input)?;
    audit_service::record_in(
        &transaction,
        "shift_definition.updated",
        "shift_definition",
        Some(&definition.id.to_string()),
        &format!(
            "Updated shift '{}' ({}) · active={}",
            definition.label, definition.code, definition.active
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(definition)
}
/// Hard-deletes an unused type; used types stay as immutable financial history.
pub fn delete(db_path: &Path, id: i64, actor: &str) -> Result<bool, AppError> {
    rules::require_id(id)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let definition = shift_definition_repo::find_by_id(&transaction, id)?.ok_or_else(|| AppError::NotFound(format!("shift definition {id}")))?;
    if shift_definition_repo::usage_count(&transaction, &definition.code)? > 0 {
        return Err(AppError::Domain {
            code: "SHIFT_DEFINITION_IN_USE",
            message: "This shift type has recorded shifts; deactivate it instead".into(),
        });
    }
    if definition.active && shift_definition_repo::active_count(&transaction)? <= 1 {
        return Err(AppError::Domain {
            code: "SHIFT_DEFINITION_LAST_ACTIVE",
            message: "At least one shift type must stay active".into(),
        });
    }
    let deleted = shift_definition_repo::delete(&transaction, id)?;
    audit_service::record_in(
        &transaction,
        "shift_definition.deleted",
        "shift_definition",
        Some(&id.to_string()),
        &format!("Deleted shift '{}' ({})", definition.label, definition.code),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(deleted)
}

