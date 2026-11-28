use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::print_request::{PrintRequest, RejectPrintRequest, RequestPrint};
use crate::services::{print_request_service, report_service};

#[tauri::command]
pub fn request_print(input: RequestPrint, state: State<'_, AppState>) -> Result<PrintRequest, AppError> {
    let actor = auth::require_any(&state, &auth::PRINT_REQUEST_ROLES)?;
    print_request_service::request(&state.db_path, input, &actor)
}

#[tauri::command]
pub fn list_pending_print_requests(state: State<'_, AppState>) -> Result<Vec<PrintRequest>, AppError> {
    auth::require_any(&state, &auth::LAB_ROLES)?;
    print_request_service::list_pending(&state.db_path)
}

#[tauri::command]
pub fn approve_print_request(id: i64, state: State<'_, AppState>) -> Result<PrintRequest, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    print_request_service::approve(&state.db_path, id, &actor)
}

#[tauri::command]
pub fn reject_print_request(
    id: i64,
    input: RejectPrintRequest,
    state: State<'_, AppState>,
) -> Result<PrintRequest, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    print_request_service::reject(&state.db_path, id, input, &actor)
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
pub fn generate_print_request_pdf(id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    Ok(report_service::print_request_pdf(&state.db_path, id)?
        .to_string_lossy()
        .into_owned())
}
