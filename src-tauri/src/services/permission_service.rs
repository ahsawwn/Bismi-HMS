//! Additive permissions layer. The capability (role) check still runs first in
//! every command; a wired action then also needs the permission. A user holds
//! a permission when they are admin (implicit, never stored or revocable),
//! hold a user grant, or their role profile holds it by default.

use std::path::Path;

use chrono::NaiveDate;
use rusqlite::Connection;

use crate::db::{self, repositories::permission_repo};
use crate::errors::AppError;
use crate::models::permission::{
    PermissionAuditEntry, PermissionAuditFilter, PermissionCategory, RoleDefaults, UserPermissions,
};
use crate::models::role::RoleProfile;
use crate::models::user::SessionUser;

mod admin;
#[cfg(test)]
mod tests;

pub use admin::{grant, restore_role_default, revoke_role_default, revoke_user_grant};

pub fn has_in(connection: &Connection, user: &SessionUser, name: &str) -> Result<bool, AppError> {
    if user.role == RoleProfile::Admin {
        return Ok(true);
    }
    permission_repo::has(connection, user.id, user.role.as_str(), name)
}

pub fn has(db_path: &Path, user: &SessionUser, name: &str) -> Result<bool, AppError> {
    has_in(&db::open(db_path)?, user, name)
}

/// The second gate, after the role check. `PERMISSION_DENIED` maps to 403.
pub fn require(db_path: &Path, user: &SessionUser, name: &str) -> Result<(), AppError> {
    if has(db_path, user, name)? {
        return Ok(());
    }
    let label = permission_repo::find(&db::open(db_path)?, name)?
        .map(|permission| permission.display_name.to_lowercase())
        .unwrap_or_else(|| name.replace('_', " "));
    Err(AppError::Domain {
        code: "PERMISSION_DENIED",
        message: format!("You don't have permission to {label}. Ask an administrator."),
    })
}

/// The catalogue grouped by category, in seed order.
pub fn list(db_path: &Path) -> Result<Vec<PermissionCategory>, AppError> {
    let mut groups: Vec<PermissionCategory> = Vec::new();
    for permission in permission_repo::list(&db::open(db_path)?)? {
        match groups.iter_mut().find(|group| group.category == permission.category) {
            Some(group) => group.permissions.push(permission),
            None => groups.push(PermissionCategory {
                category: permission.category.clone(),
                permissions: vec![permission],
            }),
        }
    }
    Ok(groups)
}

/// Anyone reads their own; only admins read someone else's.
pub fn for_user(db_path: &Path, viewer: &SessionUser, user_id: i64) -> Result<UserPermissions, AppError> {
    if viewer.id != user_id && viewer.role != RoleProfile::Admin {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "You can only see your own permissions".into(),
        });
    }
    let connection = db::open(db_path)?;
    let profile = permission_repo::user_profile(&connection, user_id)?
        .and_then(|value| RoleProfile::parse(&value))
        .ok_or_else(|| AppError::NotFound(format!("user {user_id}")))?;
    let is_admin = profile == RoleProfile::Admin;
    let role_defaults = permission_repo::role_defaults(&connection, profile.as_str())?;
    let user_grants = permission_repo::user_grants(&connection, user_id)?;
    let effective = if is_admin {
        permission_repo::list(&connection)?.into_iter().map(|p| p.name).collect()
    } else {
        let mut names = role_defaults.clone();
        for grant in &user_grants {
            if !names.contains(&grant.permission) {
                names.push(grant.permission.clone());
            }
        }
        names
    };
    Ok(UserPermissions { user_id, role: profile, is_admin, effective, role_defaults, user_grants })
}

pub fn role_defaults(db_path: &Path) -> Result<Vec<RoleDefaults>, AppError> {
    let connection = db::open(db_path)?;
    RoleProfile::ALL
        .into_iter()
        .map(|role| {
            Ok(RoleDefaults { role, permissions: permission_repo::role_defaults(&connection, role.as_str())? })
        })
        .collect()
}

pub fn audit(db_path: &Path, mut filter: PermissionAuditFilter) -> Result<Vec<PermissionAuditEntry>, AppError> {
    for date in [&mut filter.date_from, &mut filter.date_to] {
        *date = date.take().map(|value| value.trim().to_owned()).filter(|value| !value.is_empty());
        if let Some(value) = date.as_deref() {
            NaiveDate::parse_from_str(value, "%Y-%m-%d")
                .map_err(|_| AppError::Validation("dates must be YYYY-MM-DD".into()))?;
        }
    }
    filter.permission = filter.permission.map(|value| value.trim().to_owned()).filter(|value| !value.is_empty());
    permission_repo::audit::list(&db::open(db_path)?, &filter)
}
