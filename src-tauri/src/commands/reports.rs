use std::path::PathBuf;

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::report::DateRange;
use crate::services::report_service;

fn path_string(path: PathBuf) -> String {
    path.to_string_lossy().into_owned()
}

#[tauri::command]
pub fn generate_shift_report(
    shift_id: i64,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_any(&state, &auth::MANAGEMENT_ROLES)?;
    report_service::shift_report(&state.db_path, shift_id).map(path_string)
}

#[tauri::command]
pub fn generate_daily_report(date: String, state: State<'_, AppState>) -> Result<String, AppError> {
    auth::require_any(&state, &auth::MANAGEMENT_ROLES)?;
    report_service::daily_report(&state.db_path, &date).map(path_string)
}

#[tauri::command]
pub fn generate_monthly_report(
    month: String,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_any(&state, &auth::MANAGEMENT_ROLES)?;
    report_service::monthly_report(&state.db_path, &month).map(path_string)
}

#[tauri::command]
pub fn generate_doctor_performance_report(
    input: DateRange,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_any(&state, &auth::MANAGEMENT_ROLES)?;
    report_service::doctor_performance_report(&state.db_path, input).map(path_string)
}

#[tauri::command]
pub fn generate_expense_report(
    input: DateRange,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_any(&state, &auth::MANAGEMENT_ROLES)?;
    report_service::expense_report(&state.db_path, input).map(path_string)
}
