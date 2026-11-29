use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::salary_payment::{CreateSalaryPayment, SalaryPayment};
use crate::services::salary_service;

#[tauri::command]
pub fn list_payroll(
    month: String,
    state: State<'_, AppState>,
) -> Result<Vec<SalaryPayment>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    salary_service::list(&state.db_path, &month)
}

#[tauri::command]
pub fn create_salary_payment(
    input: CreateSalaryPayment,
    state: State<'_, AppState>,
) -> Result<SalaryPayment, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    salary_service::create(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn delete_salary_payment(id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    salary_service::delete(&state.db_path, id, &actor.username)
}
