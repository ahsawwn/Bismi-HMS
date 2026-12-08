use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::daily_record::{
    DailyRecord, DailyRecordDetail, FinalizeDailyRecord, ReopenDailyRecord,
};
use crate::services::daily_record_service;

#[tauri::command]
pub fn list_daily_records(state: State<'_, AppState>) -> Result<Vec<DailyRecord>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    daily_record_service::list(&state.db_path)
}

#[tauri::command]
pub fn get_daily_record(
    date: String,
    state: State<'_, AppState>,
) -> Result<DailyRecordDetail, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    daily_record_service::detail(&state.db_path, &date)
}

#[tauri::command]
pub fn finalize_daily_record(
    date: String,
    input: FinalizeDailyRecord,
    state: State<'_, AppState>,
) -> Result<DailyRecord, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "finalize_day")?;
    daily_record_service::finalize(&state.db_path, &date, input, &actor.username)
}

#[tauri::command]
pub fn reopen_daily_record(
    date: String,
    input: ReopenDailyRecord,
    state: State<'_, AppState>,
) -> Result<DailyRecord, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "finalize_day")?;
    daily_record_service::reopen(&state.db_path, &date, input, &actor.username)
}

#[tauri::command]
pub fn update_daily_record_notes(
    date: String,
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<DailyRecord, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    daily_record_service::update_notes(&state.db_path, &date, notes, &actor.username)
}
