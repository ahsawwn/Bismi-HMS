//! Grants and role-default changes. Admin only (the commands check the role and
//! `manage_permissions`); every change writes `permission_audit` and the audit log.

use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

use crate::db::{self, repositories::permission_repo};
use crate::errors::AppError;
use crate::models::permission::{GrantPermission, Permission, RevokeUserGrant, RoleDefaultChange};
use crate::models::role::RoleProfile;
use crate::models::user::SessionUser;
use crate::services::audit_service;

fn domain(code: &'static str, message: &str) -> AppError {
    AppError::Domain { code, message: message.into() }
}

fn permission(connection: &Connection, name: &str) -> Result<Permission, AppError> {
    permission_repo::find(connection, name.trim())?
        .ok_or_else(|| domain("UNKNOWN_PERMISSION", "No such permission"))
}

fn clean_notes(notes: Option<String>) -> Result<Option<String>, AppError> {
    let notes = notes.map(|value| value.trim().to_owned()).filter(|value| !value.is_empty());
    if notes.as_ref().is_some_and(|value| value.chars().count() > 500) {
        return Err(AppError::Validation("notes must be at most 500 characters".into()));
    }
    Ok(notes)
}

fn target_profile(connection: &Connection, user_id: i64) -> Result<RoleProfile, AppError> {
    permission_repo::user_profile(connection, user_id)?
        .and_then(|value| RoleProfile::parse(&value))
        .ok_or_else(|| AppError::NotFound(format!("user {user_id}")))
}

fn log(
    connection: &Connection,
    actor: &SessionUser,
    target: (Option<i64>, Option<&str>),
    permission: &Permission,
    action: &str,
    notes: Option<&str>,
) -> Result<(), AppError> {
    permission_repo::audit::insert(connection, target.0, target.1, permission.id, action, actor.id, notes)?;
    let (entity, id) = match target {
        (Some(user_id), _) => ("user", user_id.to_string()),
        (_, role) => ("role", role.unwrap_or_default().to_owned()),
    };
    audit_service::record_in(
        connection,
        &format!("permission.{action}"),
        entity,
        Some(&id),
        &format!("{} {} for {entity} {id}", action, permission.name),
        Some(&actor.username),
    )
}

/// Adds a permission to one user. Admins hold everything already.
pub fn grant(db_path: &Path, actor: &SessionUser, input: GrantPermission) -> Result<(), AppError> {
    let notes = clean_notes(input.notes)?;
    let mut connection = db::open(db_path)?;
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if target_profile(&tx, input.user_id)? == RoleProfile::Admin {
        return Err(domain("ADMIN_IMPLICIT", "Administrators already have every permission"));
    }
    let permission = permission(&tx, &input.permission_name)?;
    if !permission_repo::insert_grant(&tx, input.user_id, permission.id, actor.id, notes.as_deref())? {
        return Err(domain("PERMISSION_ALREADY_GRANTED", "This user already has that grant"));
    }
    log(&tx, actor, (Some(input.user_id), None), &permission, "granted", notes.as_deref())?;
    tx.commit()?;
    Ok(())
}

/// Removes a user grant only; the role's default (if any) is untouched.
pub fn revoke_user_grant(db_path: &Path, actor: &SessionUser, input: RevokeUserGrant) -> Result<(), AppError> {
    let notes = clean_notes(input.notes)?;
    let mut connection = db::open(db_path)?;
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let permission = permission(&tx, &input.permission_name)?;
    if !permission_repo::delete_grant(&tx, input.user_id, permission.id)? {
        return Err(domain("NO_USER_GRANT", "This user has no such grant"));
    }
    log(&tx, actor, (Some(input.user_id), None), &permission, "revoked", notes.as_deref())?;
    tx.commit()?;
    Ok(())
}

fn change_role_default(
    db_path: &Path,
    actor: &SessionUser,
    input: RoleDefaultChange,
    add: bool,
) -> Result<(), AppError> {
    if input.role == RoleProfile::Admin {
        return Err(domain("ADMIN_IMPLICIT", "Administrator permissions cannot be changed"));
    }
    let notes = clean_notes(input.notes)?;
    let mut connection = db::open(db_path)?;
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let permission = permission(&tx, &input.permission_name)?;
    let role = input.role.as_str();
    let changed = if add {
        permission_repo::insert_role_default(&tx, role, permission.id)?
    } else {
        permission_repo::delete_role_default(&tx, role, permission.id)?
    };
    if !changed {
        let message = if add { "The role already has this permission" } else { "The role does not have this permission" };
        return Err(domain("ROLE_DEFAULT_UNCHANGED", message));
    }
    log(&tx, actor, (None, Some(role)), &permission, if add { "granted" } else { "revoked" }, notes.as_deref())?;
    tx.commit()?;
    Ok(())
}

/// Takes a permission from every user of a role (destructive; the UI confirms twice).
pub fn revoke_role_default(db_path: &Path, actor: &SessionUser, input: RoleDefaultChange) -> Result<(), AppError> {
    change_role_default(db_path, actor, input, false)
}

pub fn restore_role_default(db_path: &Path, actor: &SessionUser, input: RoleDefaultChange) -> Result<(), AppError> {
    change_role_default(db_path, actor, input, true)
}
