use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::walkin_lab::{CreateWalkinLab, TurnaroundSettings, WalkinLabReceipt, WalkinLabResult};
use crate::services::{print_delivery, walkin_lab_service, walkin_lab_service::receipt};

#[tauri::command]
pub fn create_walkin_lab_visit(
    input: CreateWalkinLab,
    state: State<'_, AppState>,
) -> Result<WalkinLabResult, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    walkin_lab_service::create(&state.db_path, &state.events, &actor, input)
}

#[tauri::command]
pub fn get_walkin_lab_receipt_data(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<WalkinLabReceipt, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    receipt::data(&state.db_path, visit_id)
}

#[tauri::command]
pub fn generate_walkin_lab_receipt_pdf(visit_id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    Ok(receipt::generate(&state.db_path, visit_id)?.to_string_lossy().into_owned())
}

/// Desktop host only: ESC/POS straight to the token-slip thermal printer.
#[tauri::command]
pub fn print_walkin_lab_receipt(visit_id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    print_delivery::print_walkin_lab_receipt(&state.db_path, visit_id, &actor)?;
    Ok(true)
}

#[tauri::command]
pub fn get_lab_turnaround_settings(state: State<'_, AppState>) -> Result<TurnaroundSettings, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    walkin_lab_service::turnaround_settings(&state.db_path)
}

#[tauri::command]
pub fn save_lab_turnaround_settings(
    input: TurnaroundSettings,
    state: State<'_, AppState>,
) -> Result<TurnaroundSettings, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    walkin_lab_service::save_turnaround_settings(&state.db_path, &actor, input)
}
