use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::income::{CreateIncome, Income};
use crate::services::income_service;

#[tauri::command]
pub fn list_incomes(state: State<'_, AppState>) -> Result<Vec<Income>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    income_service::list(&state.db_path)
}

#[tauri::command]
pub fn create_income(
    input: CreateIncome,
    state: State<'_, AppState>,
) -> Result<Income, AppError> {
    let actor = auth::require_any(&state, &auth::FINANCE_ROLES)?;
    income_service::create(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn delete_income(id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::FINANCE_ROLES)?;
    income_service::delete(&state.db_path, id, &actor.username)
}
