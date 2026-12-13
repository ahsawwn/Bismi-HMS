use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::expense::{CreateExpense, Expense, ExpenseFilter};
use crate::services::expense_service;

#[tauri::command]
pub fn list_expenses(
    attributed_to_type: Option<String>,
    attributed_to_id: Option<i64>,
    expense_kind: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<Expense>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    let filter = ExpenseFilter { attributed_to_type, attributed_to_id, expense_kind, start_date, end_date };
    expense_service::list_filtered(&state.db_path, filter)
}

#[tauri::command]
pub fn list_expense_people(state: State<'_, AppState>) -> Result<Vec<expense_service::ExpensePerson>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    expense_service::list_people(&state.db_path)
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
