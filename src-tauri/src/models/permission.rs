use serde::{Deserialize, Serialize};

use crate::models::role::RoleProfile;

/// One row of the fixed permission catalogue (seeded by migration 042).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Permission {
    pub id: i64,
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub category: String,
    pub sensitive: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionCategory {
    pub category: String,
    pub permissions: Vec<Permission>,
}

/// A permission added to one user on top of their role.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserGrant {
    pub permission: String,
    pub display_name: String,
    pub category: String,
    pub granted_by: Option<String>,
    pub granted_at: String,
    pub notes: Option<String>,
}

/// What a user can do: role defaults + user grants. Admin holds everything.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserPermissions {
    pub user_id: i64,
    pub role: RoleProfile,
    pub is_admin: bool,
    pub effective: Vec<String>,
    pub role_defaults: Vec<String>,
    pub user_grants: Vec<UserGrant>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleDefaults {
    pub role: RoleProfile,
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionAuditEntry {
    pub id: i64,
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub role: Option<String>,
    pub permission: String,
    pub display_name: String,
    pub action: String,
    pub actor_name: String,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionAuditFilter {
    #[serde(default)]
    pub user_id: Option<i64>,
    #[serde(default)]
    pub permission: Option<String>,
    #[serde(default)]
    pub date_from: Option<String>,
    #[serde(default)]
    pub date_to: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantPermission {
    pub user_id: i64,
    pub permission_name: String,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevokeUserGrant {
    pub user_id: i64,
    pub permission_name: String,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleDefaultChange {
    pub role: RoleProfile,
    pub permission_name: String,
    #[serde(default)]
    pub notes: Option<String>,
}
