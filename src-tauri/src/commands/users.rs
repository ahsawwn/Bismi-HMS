use serde::Deserialize;
use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::user::{CreateUser, UpdateUser, User};
use crate::services::user_service;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResetUserPassword {
    pub password: String,
}

#[tauri::command]
pub fn list_users(state: State<'_, AppState>) -> Result<Vec<User>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    user_service::list(&state.db_path)
}

#[tauri::command]
pub fn create_user(input: CreateUser, state: State<'_, AppState>) -> Result<User, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_users")?;
    user_service::create(&state.db_path, actor.id, input)
}

#[tauri::command]
pub fn update_user(
    id: i64,
    input: UpdateUser,
    state: State<'_, AppState>,
) -> Result<User, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_users")?;
    user_service::update(&state.db_path, actor.id, id, input)
}

#[tauri::command]
pub fn deactivate_user(id: i64, state: State<'_, AppState>) -> Result<User, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_users")?;
    user_service::deactivate(&state.db_path, actor.id, id)
}

#[tauri::command]
pub fn reset_user_password(
    id: i64,
    input: ResetUserPassword,
    state: State<'_, AppState>,
) -> Result<bool, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_users")?;
    user_service::reset_password(&state.db_path, actor.id, id, input.password)?;
    Ok(true)
}
