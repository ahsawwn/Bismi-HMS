use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::staff::{CreateStaff, Staff, UpdateStaff};
use crate::services::staff_service;

#[tauri::command]
pub fn list_staff(state: State<'_, AppState>) -> Result<Vec<Staff>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    staff_service::list(&state.db_path)
}

#[tauri::command]
pub fn create_staff(
    input: CreateStaff,
    state: State<'_, AppState>,
) -> Result<Staff, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    staff_service::create(&state.db_path, input)
}

#[tauri::command]
pub fn update_staff(
    id: i64,
    input: UpdateStaff,
    state: State<'_, AppState>,
) -> Result<Staff, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    staff_service::update(&state.db_path, id, input)
}

#[tauri::command]
pub fn deactivate_staff(id: i64, state: State<'_, AppState>) -> Result<Staff, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    staff_service::deactivate(&state.db_path, id)
}

#[tauri::command]
pub fn reactivate_staff(id: i64, state: State<'_, AppState>) -> Result<Staff, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    staff_service::reactivate(&state.db_path, id)
}
