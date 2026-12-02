use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::services::{print_delivery, report_service};

#[tauri::command]
pub fn print_token_slip(visit_id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    print_delivery::print_token_slip(&state.db_path, visit_id, &actor)?;
    Ok(true)
}

#[tauri::command]
pub fn print_iv_slip(visit_id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    print_delivery::print_iv_slip(&state.db_path, visit_id, &actor)?;
    Ok(true)
}

#[tauri::command]
pub fn print_invoice_receipt(visit_id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::FINANCE_ROLES)?;
    print_delivery::print_invoice_receipt(&state.db_path, visit_id, &actor)?;
    Ok(true)
}

#[tauri::command]
pub fn generate_invoice_document(
    visit_id: i64,
    format: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    Ok(
        report_service::invoice_document(&state.db_path, visit_id, format.as_deref())?
            .to_string_lossy()
            .into_owned(),
    )
}

#[tauri::command]
pub fn print_invoice_document(
    visit_id: i64,
    format: Option<String>,
    state: State<'_, AppState>,
) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::FINANCE_ROLES)?;
    print_delivery::print_invoice_document(&state.db_path, visit_id, format.as_deref(), &actor)?;
    Ok(true)
}
