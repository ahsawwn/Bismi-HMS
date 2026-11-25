use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::doctor::{CreateDoctor, Doctor, UpdateDoctor};
use crate::models::user::Role;
use crate::services::doctor_service;

#[tauri::command]
pub fn list_doctors(state: State<'_, AppState>) -> Result<Vec<Doctor>, AppError> {
    auth::require_authenticated(&state)?;
    doctor_service::list(&state.db_path)
}

#[tauri::command]
pub fn create_doctor(
    input: CreateDoctor,
    state: State<'_, AppState>,
) -> Result<Doctor, AppError> {
    auth::require_any(&state, &[Role::Admin])?;
    doctor_service::create(&state.db_path, input)
}

#[tauri::command]
pub fn update_doctor(
    id: i64,
    input: UpdateDoctor,
    state: State<'_, AppState>,
) -> Result<Doctor, AppError> {
    auth::require_any(&state, &[Role::Admin])?;
    doctor_service::update(&state.db_path, id, input)
}

#[tauri::command]
pub fn deactivate_doctor(id: i64, state: State<'_, AppState>) -> Result<Doctor, AppError> {
    auth::require_any(&state, &[Role::Admin])?;
    doctor_service::deactivate(&state.db_path, id)
}
