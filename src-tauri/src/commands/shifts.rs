use tauri::State;

use crate::db::AppState;
use crate::errors::AppError;
use crate::models::shift::{CloseShift, OpenShift, Shift};
use crate::services::shift_service;

#[tauri::command]
pub fn get_active_shift(state: State<'_, AppState>) -> Result<Option<Shift>, AppError> {
    shift_service::active(&state.db_path)
}

#[tauri::command]
pub fn open_shift(input: OpenShift, state: State<'_, AppState>) -> Result<Shift, AppError> {
    shift_service::open(&state.db_path, input)
}

#[tauri::command]
pub fn close_shift(input: CloseShift, state: State<'_, AppState>) -> Result<Shift, AppError> {
    shift_service::close(&state.db_path, input)
}

#[tauri::command]
pub fn list_shifts(state: State<'_, AppState>) -> Result<Vec<Shift>, AppError> {
    shift_service::list(&state.db_path)
}
