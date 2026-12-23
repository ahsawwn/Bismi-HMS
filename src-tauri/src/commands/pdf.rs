use tauri::{AppHandle, State};

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::pdf_template::{
    CreatePdfTemplate, DuplicatePdfTemplate, PdfTemplate, SavePdfTemplate,
};
use crate::services::{pdf_open_service, pdf_save_service, pdf_template_service};

#[tauri::command]
pub fn list_templates(state: State<'_, AppState>) -> Result<Vec<PdfTemplate>, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    pdf_template_service::list(&state.db_path)
}

#[tauri::command]
pub fn get_template(id: i64, state: State<'_, AppState>) -> Result<PdfTemplate, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    pdf_template_service::get_template(&state.db_path, id)
}

#[tauri::command]
pub fn get_active_template(
    kind: String,
    state: State<'_, AppState>,
) -> Result<PdfTemplate, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    pdf_template_service::get_active_template(&state.db_path, &kind)
}

#[tauri::command]
pub fn create_template(
    input: CreatePdfTemplate,
    state: State<'_, AppState>,
) -> Result<PdfTemplate, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    pdf_template_service::create_template(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn update_template(
    id: i64,
    input: SavePdfTemplate,
    state: State<'_, AppState>,
) -> Result<PdfTemplate, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    pdf_template_service::update_template(&state.db_path, id, input, &actor.username)
}

#[tauri::command]
pub fn duplicate_template(
    id: i64,
    input: DuplicatePdfTemplate,
    state: State<'_, AppState>,
) -> Result<PdfTemplate, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    pdf_template_service::duplicate_template(&state.db_path, id, input, &actor.username)
}

#[tauri::command]
pub fn delete_template(id: i64, state: State<'_, AppState>) -> Result<(), AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    pdf_template_service::delete_template(&state.db_path, id, &actor.username)
}

#[tauri::command]
pub fn set_active_template(
    id: i64,
    state: State<'_, AppState>,
) -> Result<PdfTemplate, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    pdf_template_service::set_active_template(&state.db_path, id, &actor.username)
}

#[tauri::command]
pub fn reset_template_to_builtin(
    id: i64,
    state: State<'_, AppState>,
) -> Result<PdfTemplate, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    pdf_template_service::reset_template_to_builtin(&state.db_path, id, &actor.username)
}

#[tauri::command]
pub fn import_template_json(
    input: CreatePdfTemplate,
    state: State<'_, AppState>,
) -> Result<PdfTemplate, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    pdf_template_service::import_template_json(
        &state.db_path,
        &input.kind,
        &input.name,
        input.paper_width_mm,
        input.paper_height_mm,
        &input.template_json,
        &actor.username,
    )
}

#[tauri::command]
pub fn export_template_json(id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    pdf_template_service::export_template_json(&state.db_path, id)
}

#[tauri::command]
pub fn reload_builtin_templates(state: State<'_, AppState>) -> Result<usize, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    pdf_template_service::reload_builtin_templates(&state.db_path, &actor.username)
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

/// Device-local: saves bytes on this device and opens them in the system PDF
/// viewer. Android returns a FileProvider `content://` URI (cache dir +
/// ACTION_VIEW); desktop returns the saved path, opened with the opener plugin.
/// No AppState/role check: Android has no AppState, and the bytes were already
/// fetched over the authenticated API. Async so the Android plugin call never
/// blocks the main thread.
#[tauri::command]
pub async fn save_pdf_and_open(
    app: AppHandle,
    bytes: Vec<u8>,
    filename: String,
) -> Result<String, AppError> {
    pdf_open_service::save_and_open(&app, &bytes, &filename).await
}
