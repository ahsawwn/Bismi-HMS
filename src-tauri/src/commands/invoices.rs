use std::path::PathBuf;

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::visit::{Visit, VisitDetail};
use crate::services::reports::pdf::invoice_receipt;
use crate::services::{invoice_service, report_service};

#[tauri::command]
pub fn list_invoices(state: State<'_, AppState>) -> Result<Vec<Visit>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    invoice_service::list(&state.db_path)
}

#[tauri::command]
pub fn get_invoice(id: i64, state: State<'_, AppState>) -> Result<VisitDetail, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    invoice_service::get(&state.db_path, id)
}

#[tauri::command]
pub fn generate_invoice_pdf(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<PathBuf, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    invoice_service::pdf(&state.db_path, visit_id)
}

#[tauri::command]
pub fn generate_invoice_receipt(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<PathBuf, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    invoice_receipt::generate(&state.db_path, visit_id)
}

#[tauri::command]
pub fn print_packet(visit_id: i64, state: State<'_, AppState>) -> Result<PathBuf, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    report_service::print_packet(&state.db_path, visit_id)
}
