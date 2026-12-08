use std::path::PathBuf;

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::report::{DateRange, PayslipInput};
use crate::services::report_service;

fn path_string(path: PathBuf) -> String {
    path.to_string_lossy().into_owned()
}

#[tauri::command]
pub fn generate_shift_report(
    shift_id: i64,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_with(&state, &auth::ADMIN_ONLY, "export_data")?;
    report_service::shift_report(&state.db_path, shift_id).map(path_string)
}

#[tauri::command]
pub fn generate_daily_report(date: String, state: State<'_, AppState>) -> Result<String, AppError> {
    auth::require_with(&state, &auth::ADMIN_ONLY, "export_data")?;
    report_service::daily_report(&state.db_path, &date).map(path_string)
}

#[tauri::command]
pub fn generate_monthly_report(
    month: String,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_with(&state, &auth::ADMIN_ONLY, "export_data")?;
    report_service::monthly_report(&state.db_path, &month).map(path_string)
}

#[tauri::command]
pub fn generate_doctor_performance_report(
    input: DateRange,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_with(&state, &auth::ADMIN_ONLY, "export_data")?;
    report_service::doctor_performance_report(&state.db_path, input).map(path_string)
}

#[tauri::command]
pub fn generate_expense_report(
    input: DateRange,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_with(&state, &auth::ADMIN_ONLY, "export_data")?;
    report_service::expense_report(&state.db_path, input).map(path_string)
}

#[tauri::command]
pub fn generate_day_book_report(
    date: String,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_with(&state, &auth::ADMIN_ONLY, "export_data")?;
    report_service::day_book_report(&state.db_path, &date).map(path_string)
}

#[tauri::command]
pub fn generate_payslip_report(
    input: PayslipInput,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    report_service::payslip_report(&state.db_path, input).map(path_string)
}

#[tauri::command]
pub fn generate_payroll_summary_report(
    month: String,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_with(&state, &auth::ADMIN_ONLY, "export_data")?;
    report_service::payroll_summary_report(&state.db_path, &month).map(path_string)
}

/// Shift History (A4): shifts, worked hours, pauses and lateness per staff member.
#[tauri::command]
pub fn generate_shift_history_report(
    input: crate::models::shift::ShiftWorkQuery,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "export_data")?;
    report_service::shift_history_report(&state.db_path, input, &actor).map(path_string)
}
