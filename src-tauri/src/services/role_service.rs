use std::path::Path;

use rusqlite::Connection;

use crate::db::{self, repositories::role_repo};
use crate::errors::AppError;
use crate::models::role::{
    Capability, CreateRole, RoleDefinition, RoleProfile, RoleProfileInfo, UpdateRole,
};
use crate::services::{audit_service, role_rules as rules};

#[cfg(test)]
mod role_service_tests;
#[cfg(test)]
mod test_support;

pub fn list(db_path: &Path) -> Result<Vec<RoleDefinition>, AppError> {
    let connection = db::open(db_path)?;
    role_repo::list(&connection)?
        .into_iter()
        .map(|row| {
            let permissions = role_repo::permissions(&connection, &row.code)?;
            Ok(role_repo::assemble(row, permissions))
        })
        .collect()
}

pub fn profiles() -> Vec<RoleProfileInfo> {
    RoleProfile::ALL
        .into_iter()
        .map(|profile| RoleProfileInfo {
            profile,
            label: profile.label(),
            allowed_permissions: Capability::ceiling(profile),
        })
        .collect()
}

/// Called by user management so an inactive or deleted role can never be
/// assigned, even if a stale client still offers it.
pub fn ensure_active(connection: &Connection, code: &str) -> Result<RoleDefinition, AppError> {
    let code = rules::validate_code(code)?;
    match role_repo::get(connection, &code)? {
        Some(role) if role.active => Ok(role),
        _ => Err(AppError::Domain {
            code: "ROLE_NOT_AVAILABLE",
            message: format!("Role '{code}' is not available"),
        }),
    }
}

pub fn create(
    db_path: &Path,
    mut input: CreateRole,
    actor: &str,
) -> Result<RoleDefinition, AppError> {
    if input.profile == RoleProfile::Admin {
        return Err(AppError::Domain {
            code: "ROLE_ADMIN_RESERVED",
            message: "The administrator profile cannot be assigned to another role".into(),
        });
    }
    input.code = rules::validate_code(&input.code)?;
    input.label = rules::validate_label(&input.label)?;
    input.sort_order = rules::validate_sort_order(input.sort_order)?;
    input.permissions = rules::validate_permissions(input.profile, &input.permissions)?;

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    if role_repo::find(&transaction, &input.code)?.is_some() {
        return Err(AppError::Domain {
            code: "ROLE_EXISTS",
            message: format!("Role code '{}' already exists", input.code),
        });
    }
    role_repo::create(&transaction, &input)?;
    audit_service::record_in(
        &transaction,
        "role.created",
        "role",
        Some(&input.code),
        &format!("Created role '{}' ({})", input.label, input.code),
        Some(actor),
    )?;
    let role = role_repo::get(&transaction, &input.code)?
        .ok_or_else(|| AppError::NotFound(format!("role {}", input.code)))?;
    transaction.commit()?;
    Ok(role)
}

pub fn update(
    db_path: &Path,
    code: &str,
    mut input: UpdateRole,
    actor: &str,
) -> Result<RoleDefinition, AppError> {
    input.label = rules::validate_label(&input.label)?;
    input.sort_order = rules::validate_sort_order(input.sort_order)?;

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let existing = role_repo::get(&transaction, code)?
        .ok_or_else(|| AppError::NotFound(format!("role {code}")))?;
    if existing.code == "admin" {
        return Err(AppError::Domain {
            code: "ADMIN_ROLE_IMMUTABLE",
            message: "The administrator role cannot be edited".into(),
        });
    }
    input.permissions = rules::validate_permissions(existing.profile, &input.permissions)?;
    if !input.active && role_repo::count_active_users(&transaction, code)? > 0 {
        return Err(AppError::Domain {
            code: "ROLE_IN_USE",
            message: "Reassign users before deactivating this role".into(),
        });
    }

    role_repo::update(&transaction, code, &input)?;
    audit_service::record_in(
        &transaction,
        "role.updated",
        "role",
        Some(code),
        &format!(
            "Updated role '{}' ({}) · active={}",
            input.label, code, input.active
        ),
        Some(actor),
    )?;
    let role = role_repo::get(&transaction, code)?
        .ok_or_else(|| AppError::NotFound(format!("role {code}")))?;
    transaction.commit()?;
    Ok(role)
}
