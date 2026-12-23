use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::printer::{PrinterListResult, TestPrintResult};
use crate::services::{print_delivery, printer_service, report_service};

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

/// Windows' (or CUPS') own printer list, live status, and whether the saved
/// thermal/desk names are among them. Settings → Printing's three sections.
#[tauri::command]
pub fn list_printers(state: State<'_, AppState>) -> Result<PrinterListResult, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    printer_service::list_printers(&state.db_path)
}

/// Opens Windows' "Printers & scanners" page, for the "Add printer in
/// Windows…" button shown when a driver isn't installed yet.
#[tauri::command]
pub fn open_windows_printer_settings(state: State<'_, AppState>) -> Result<(), AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    printer_service::open_windows_printer_settings()
}

/// Sends a short test job to the configured thermal or desk printer, using
/// exactly the delivery path a real document would use.
#[tauri::command]
pub fn test_print(target: String, state: State<'_, AppState>) -> Result<TestPrintResult, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    printer_service::test_print(&state.db_path, &target)
}
