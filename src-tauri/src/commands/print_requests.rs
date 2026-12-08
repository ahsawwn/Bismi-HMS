use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::print_request::{
    PrintRequest, ReadyPrescription, RejectPrintRequest, RequestPrint,
};
use crate::services::{print_delivery, print_request_service, report_service};

#[tauri::command]
pub fn request_print(
    input: RequestPrint,
    state: State<'_, AppState>,
) -> Result<PrintRequest, AppError> {
    let actor = auth::require_any(&state, &auth::PRINT_REQUEST_ROLES)?;
    print_request_service::request(&state.db_path, &state.events, input, &actor)
}

#[tauri::command]
pub fn list_pending_print_requests(
    state: State<'_, AppState>,
) -> Result<Vec<PrintRequest>, AppError> {
    auth::require_any(&state, &auth::LAB_ROLES)?;
    print_request_service::list_pending(&state.db_path)
}

#[tauri::command]
pub fn approve_print_request(
    id: i64,
    state: State<'_, AppState>,
) -> Result<PrintRequest, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    print_request_service::approve(&state.db_path, &state.events, id, &actor)
}

#[tauri::command]
pub fn reject_print_request(
    id: i64,
    input: RejectPrintRequest,
    state: State<'_, AppState>,
) -> Result<PrintRequest, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    print_request_service::reject(&state.db_path, &state.events, id, input, &actor)
}

#[tauri::command]
pub fn poll_print_request(id: i64, state: State<'_, AppState>) -> Result<PrintRequest, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    print_request_service::get(&state.db_path, id)
}

#[tauri::command]
pub fn mark_printed(id: i64, state: State<'_, AppState>) -> Result<PrintRequest, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    print_request_service::mark_printed(&state.db_path, id, &actor)
}

#[tauri::command]
pub fn list_print_inbox(state: State<'_, AppState>) -> Result<Vec<PrintRequest>, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    print_request_service::list_inbox(&state.db_path)
}

#[tauri::command]
pub fn list_ready_prescriptions(
    state: State<'_, AppState>,
) -> Result<Vec<ReadyPrescription>, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    print_request_service::list_ready_prescriptions(&state.db_path)
}

#[tauri::command]
pub fn generate_print_request_pdf(id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    Ok(report_service::print_request_pdf(&state.db_path, id)?
        .to_string_lossy()
        .into_owned())
}

/// Desktop-only: write a released A4 clinical PDF to a user-chosen path. `bytes` is
/// a lab report the SPA rendered from its template; without it Rust builds the PDF.
#[tauri::command]
pub fn save_print_request_pdf(
    id: i64,
    path: String,
    bytes: Option<Vec<u8>>,
    state: State<'_, AppState>,
) -> Result<bool, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    print_delivery::save_clinical_pdf(&state.db_path, id, std::path::Path::new(&path), bytes)?;
    Ok(true)
}

/// Desktop-only: send a released A4 clinical PDF to the OS print spooler.
#[tauri::command]
pub fn print_print_request_pdf(
    id: i64,
    bytes: Option<Vec<u8>>,
    state: State<'_, AppState>,
) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    print_delivery::print_clinical_pdf(&state.db_path, id, bytes, &actor)?;
    Ok(true)
}
