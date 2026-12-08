//! Read-only phone boards: admin/reception Today, appointments, frequent tests.

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::today::{AdminTodaySummary, Appointment, FrequentLabTest};
use crate::services::today_service;

#[tauri::command]
pub fn get_admin_today_summary(state: State<'_, AppState>) -> Result<AdminTodaySummary, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    today_service::admin_summary(&state.db_path)
}

#[tauri::command]
pub fn get_appointments_for_date(
    date: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<Appointment>, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    today_service::appointments_for_date(&state.db_path, date.as_deref())
}

#[tauri::command]
pub fn list_frequent_lab_tests(state: State<'_, AppState>) -> Result<Vec<FrequentLabTest>, AppError> {
    auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    today_service::frequent_lab_tests(&state.db_path)
}
