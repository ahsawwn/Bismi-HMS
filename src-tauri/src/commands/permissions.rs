use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::permission::{
    GrantPermission, PermissionAuditEntry, PermissionAuditFilter, PermissionCategory, RevokeUserGrant,
    RoleDefaultChange, RoleDefaults, UserPermissions,
};
use crate::models::role::RoleProfile;
use crate::services::permission_service;

#[tauri::command]
pub fn list_permissions(state: State<'_, AppState>) -> Result<Vec<PermissionCategory>, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    permission_service::list(&state.db_path)
}

#[tauri::command]
pub fn get_user_permissions(user_id: i64, state: State<'_, AppState>) -> Result<UserPermissions, AppError> {
    let viewer = auth::require_any(&state, &auth::ALL_ROLES)?;
    permission_service::for_user(&state.db_path, &viewer, user_id)
}

#[tauri::command]
pub fn list_role_default_permissions(state: State<'_, AppState>) -> Result<Vec<RoleDefaults>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    permission_service::role_defaults(&state.db_path)
}

#[tauri::command]
pub fn list_permission_audit(
    user_id: Option<i64>,
    permission: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<PermissionAuditEntry>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    let filter = PermissionAuditFilter { user_id, permission, date_from, date_to };
    permission_service::audit(&state.db_path, filter)
}

#[tauri::command]
pub fn grant_permission(
    user_id: i64,
    permission_name: String,
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_permissions")?;
    permission_service::grant(&state.db_path, &actor, GrantPermission { user_id, permission_name, notes })
}

#[tauri::command]
pub fn revoke_user_grant(
    user_id: i64,
    permission_name: String,
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_permissions")?;
    permission_service::revoke_user_grant(&state.db_path, &actor, RevokeUserGrant { user_id, permission_name, notes })
}

#[tauri::command]
pub fn revoke_role_default(
    role: RoleProfile,
    permission_name: String,
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_permissions")?;
    permission_service::revoke_role_default(&state.db_path, &actor, RoleDefaultChange { role, permission_name, notes })
}

#[tauri::command]
pub fn restore_role_default(
    role: RoleProfile,
    permission_name: String,
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_permissions")?;
    permission_service::restore_role_default(&state.db_path, &actor, RoleDefaultChange { role, permission_name, notes })
}
