use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::expense::{CreateExpense, Expense};
use crate::services::expense_service;

#[tauri::command]
pub fn list_expenses(state: State<'_, AppState>) -> Result<Vec<Expense>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    expense_service::list(&state.db_path)
}

#[tauri::command]
pub fn create_expense(
    input: CreateExpense,
    state: State<'_, AppState>,
) -> Result<Expense, AppError> {
    let actor = auth::require_any(&state, &auth::FINANCE_ROLES)?;
    expense_service::create(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn delete_expense(id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::FINANCE_ROLES)?;
    expense_service::delete(&state.db_path, id, &actor.username)
}
