use std::path::Path;

use rusqlite::Connection;
use serde_json::json;

use crate::db::{self, repositories::{audit_repo, role_repo}};
use crate::errors::AppError;
use crate::models::role::{
    Capability, CreateRole, RoleCapabilityChange, RoleDefinition, RoleProfile, RoleProfileInfo,
    UpdateRole,
};
use crate::services::{audit_service, role_rules as rules};

const CAPABILITY_ADDED: &str = "role.capability.added";
const CAPABILITY_REMOVED: &str = "role.capability.removed";
const CAPABILITY_EVENTS: [&str; 2] = [CAPABILITY_ADDED, CAPABILITY_REMOVED];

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

    let removed: Vec<Capability> = existing
        .permissions
        .iter()
        .copied()
        .filter(|capability| !input.permissions.contains(capability))
        .collect();
    let added: Vec<Capability> = input
        .permissions
        .iter()
        .copied()
        .filter(|capability| !existing.permissions.contains(capability))
        .collect();
    let critical_removed: Vec<Capability> =
        removed.iter().copied().filter(|c| c.is_critical()).collect();
    let affected_user_count = role_repo::count_active_users(&transaction, code)?;

    if !critical_removed.is_empty() && !input.confirmed {
        let names: Vec<&str> = critical_removed.iter().map(|c| c.label()).collect();
        return Err(AppError::with_data(
            "CRITICAL_CAPABILITY_REMOVAL_REQUIRES_CONFIRMATION",
            format!(
                "Removing {} from the '{}' role affects {} active user(s). Confirm to continue.",
                names.join(", "),
                existing.label,
                affected_user_count
            ),
            json!({
                "roleCode": code,
                "roleLabel": existing.label,
                "capabilities": critical_removed.iter().map(|c| c.as_str()).collect::<Vec<_>>(),
                "capabilityLabels": names,
                "affectedUserCount": affected_user_count,
            }),
        ));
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
    for capability in &removed {
        log_capability_change(
            &transaction, CAPABILITY_REMOVED, code, &input.label, *capability,
            affected_user_count, actor,
        )?;
    }
    for capability in &added {
        log_capability_change(
            &transaction, CAPABILITY_ADDED, code, &input.label, *capability,
            affected_user_count, actor,
        )?;
    }
    let role = role_repo::get(&transaction, code)?
        .ok_or_else(|| AppError::NotFound(format!("role {code}")))?;
    transaction.commit()?;
    Ok(role)
}

fn log_capability_change(
    connection: &Connection,
    event_type: &str,
    role_code: &str,
    role_label: &str,
    capability: Capability,
    affected_user_count: i64,
    actor: &str,
) -> Result<(), AppError> {
    let verb = if event_type == CAPABILITY_ADDED { "Added" } else { "Removed" };
    let preposition = if event_type == CAPABILITY_ADDED { "to" } else { "from" };
    audit_service::record_in_meta(
        connection,
        event_type,
        "role",
        Some(role_code),
        &format!(
            "{verb} capability \"{}\" {preposition} role \"{role_label}\" (affects {affected_user_count} active user(s))",
            capability.as_str(),
        ),
        Some(actor),
        &json!({
            "capability": capability.as_str(),
            "capabilityLabel": capability.label(),
            "roleCode": role_code,
            "roleLabel": role_label,
            "affectedUserCount": affected_user_count,
            "wasCritical": capability.is_critical(),
        }),
    )
}

/// Last 20 role-capability changes, newest first, for the Settings -> Roles
/// "Recent changes" panel.
pub fn list_capability_changes(db_path: &Path) -> Result<Vec<RoleCapabilityChange>, AppError> {
    let connection = db::open(db_path)?;
    audit_repo::list_by_event_types(&connection, &CAPABILITY_EVENTS, 20)?
        .into_iter()
        .map(parse_capability_change)
        .collect()
}

fn parse_capability_change(row: crate::models::audit_log::AuditLog) -> Result<RoleCapabilityChange, AppError> {
    let metadata: serde_json::Value = row
        .metadata
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(|_| AppError::InvariantViolated("corrupt role change metadata".into()))?
        .unwrap_or(serde_json::Value::Null);
    let capability = metadata
        .get("capability")
        .and_then(|v| v.as_str())
        .and_then(Capability::parse)
        .ok_or_else(|| AppError::InvariantViolated("role change metadata missing capability".into()))?;
    Ok(RoleCapabilityChange {
        id: row.id,
        event_type: row.event_type,
        role_code: metadata.get("roleCode").and_then(|v| v.as_str()).unwrap_or_default().into(),
        role_label: metadata.get("roleLabel").and_then(|v| v.as_str()).unwrap_or_default().into(),
        capability,
        capability_label: capability.label().into(),
        was_critical: metadata.get("wasCritical").and_then(|v| v.as_bool()).unwrap_or(false),
        affected_user_count: metadata.get("affectedUserCount").and_then(|v| v.as_i64()).unwrap_or(0),
        actor: row.actor,
        created_at: row.created_at,
    })
}

/// Reverses the single most recent capability change (add <-> remove) for
/// its role, then logs the reversal itself as a new event — so only the
/// latest change is ever undoable, matching the append-only audit log.
pub fn undo_last_capability_change(db_path: &Path, actor: &str) -> Result<RoleDefinition, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let last = audit_repo::list_by_event_types(&transaction, &CAPABILITY_EVENTS, 1)?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::Domain {
            code: "NO_CHANGE_TO_UNDO",
            message: "There is no recent role-capability change to undo".into(),
        })?;
    let change = parse_capability_change(last)?;
    let role = role_repo::get(&transaction, &change.role_code)?
        .ok_or_else(|| AppError::NotFound(format!("role {}", change.role_code)))?;

    let was_added = change.event_type == CAPABILITY_ADDED;
    let mut permissions = role.permissions.clone();
    if was_added {
        permissions.retain(|c| *c != change.capability);
    } else if !permissions.contains(&change.capability) {
        permissions.push(change.capability);
    }
    role_repo::replace_permissions(&transaction, &change.role_code, &permissions)?;

    let undo_event = if was_added { CAPABILITY_REMOVED } else { CAPABILITY_ADDED };
    let affected_user_count = role_repo::count_active_users(&transaction, &change.role_code)?;
    audit_service::record_in_meta(
        &transaction,
        undo_event,
        "role",
        Some(&change.role_code),
        &format!(
            "Undo: {} capability \"{}\" {} role \"{}\" (affects {} active user(s))",
            if was_added { "removed" } else { "restored" },
            change.capability.as_str(),
            if was_added { "from" } else { "to" },
            change.role_label,
            affected_user_count,
        ),
        Some(actor),
        &json!({
            "capability": change.capability.as_str(),
            "capabilityLabel": change.capability.label(),
            "roleCode": change.role_code,
            "roleLabel": change.role_label,
            "affectedUserCount": affected_user_count,
            "wasCritical": change.capability.is_critical(),
            "undoOf": change.id,
        }),
    )?;
    let updated = role_repo::get(&transaction, &change.role_code)?
        .ok_or_else(|| AppError::NotFound(format!("role {}", change.role_code)))?;
    transaction.commit()?;
    Ok(updated)
}
