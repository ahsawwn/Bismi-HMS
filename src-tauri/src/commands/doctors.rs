use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::doctor::{CreateDoctor, Doctor, UpdateDoctor};
use crate::services::doctor_service;

#[tauri::command]
pub fn list_doctors(state: State<'_, AppState>) -> Result<Vec<Doctor>, AppError> {
    auth::require_authenticated(&state)?;
    doctor_service::list(&state.db_path)
}

#[tauri::command]
pub fn create_doctor(input: CreateDoctor, state: State<'_, AppState>) -> Result<Doctor, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    doctor_service::create(&state.db_path, input)
}

#[tauri::command]
pub fn update_doctor(
    id: i64,
    input: UpdateDoctor,
    state: State<'_, AppState>,
) -> Result<Doctor, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    doctor_service::update(&state.db_path, id, input)
}

#[tauri::command]
pub fn deactivate_doctor(id: i64, state: State<'_, AppState>) -> Result<Doctor, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    doctor_service::deactivate(&state.db_path, id)
}

#[tauri::command]
pub fn list_on_duty_doctors(state: State<'_, AppState>) -> Result<Vec<Doctor>, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    doctor_service::list_on_duty(&state.db_path)
}

#[tauri::command]
pub fn set_doctor_duty(
    id: i64,
    on_duty: bool,
    reason: Option<String>,
    state: State<'_, AppState>,
) -> Result<Doctor, AppError> {
    let actor = auth::require_any(&state, &auth::DUTY_ROLES)?;
    doctor_service::set_duty(&state.db_path, &state.events, &actor, id, on_duty, reason)
}
