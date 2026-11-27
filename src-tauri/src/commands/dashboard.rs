use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::dashboard::DashboardSummary;
use crate::services::dashboard_service;

#[tauri::command]
pub fn get_dashboard_summary(state: State<'_, AppState>) -> Result<DashboardSummary, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    dashboard_service::summary(&state.db_path)
}
