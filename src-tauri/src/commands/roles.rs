use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::role::{CreateRole, RoleDefinition, RoleProfileInfo, UpdateRole};
use crate::services::role_service;

#[tauri::command]
pub fn list_roles(state: State<'_, AppState>) -> Result<Vec<RoleDefinition>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    role_service::list(&state.db_path)
}

#[tauri::command]
pub fn list_role_profiles(
    state: State<'_, AppState>,
) -> Result<Vec<RoleProfileInfo>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    Ok(role_service::profiles())
}

#[tauri::command]
pub fn create_role(
    input: CreateRole,
    state: State<'_, AppState>,
) -> Result<RoleDefinition, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    role_service::create(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn update_role(
    code: String,
    input: UpdateRole,
    state: State<'_, AppState>,
) -> Result<RoleDefinition, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    role_service::update(&state.db_path, &code, input, &actor.username)
}
