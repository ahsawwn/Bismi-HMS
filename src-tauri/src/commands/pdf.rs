use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::pdf_template::{PdfTemplate, SavePdfTemplate};
use crate::services::{pdf_save_service, pdf_template_service};

#[tauri::command]
pub fn list_pdf_templates(state: State<'_, AppState>) -> Result<Vec<PdfTemplate>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    pdf_template_service::list(&state.db_path)
}

#[tauri::command]
pub fn get_pdf_template(kind: String, state: State<'_, AppState>) -> Result<PdfTemplate, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    pdf_template_service::get(&state.db_path, &kind)
}

#[tauri::command]
pub fn save_pdf_template(
    kind: String,
    input: SavePdfTemplate,
    state: State<'_, AppState>,
) -> Result<PdfTemplate, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    pdf_template_service::save(&state.db_path, &kind, input, &actor.username)
}

#[tauri::command]
pub fn reset_pdf_template(
    kind: String,
    state: State<'_, AppState>,
) -> Result<PdfTemplate, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    pdf_template_service::reset_to_builtin(&state.db_path, &kind, &actor.username)
}

/// Writes already-rendered bytes; no PDF generation happens in Rust.
#[tauri::command]
pub fn save_pdf_bytes(
    bytes: Vec<u8>,
    default_name: String,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    pdf_save_service::save(&bytes, &default_name)
}
