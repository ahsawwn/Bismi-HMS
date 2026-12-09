//! Patient document library (`document_service`). Thin: auth, then the service.

use std::path::PathBuf;

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::document::{RecentDocument, SaveDocumentInput, SavedDocument};
use crate::services::document_service;

/// Files bytes a client just rendered (pdfme, or a PDF downloaded over HTTP).
#[tauri::command]
pub fn save_generated_pdf(bytes: Vec<u8>, input: SaveDocumentInput, state: State<'_, AppState>) -> Result<String, AppError> {
    let actor = auth::require_any(&state, &auth::DOCUMENT_ROLES)?;
    document_service::save_generated(&state.db_path, &actor, &bytes, &input)
}

/// Desktop host only: files a PDF the Rust engine wrote under the data folder.
#[tauri::command]
pub fn save_generated_pdf_file(path: String, input: SaveDocumentInput, state: State<'_, AppState>) -> Result<String, AppError> {
    let actor = auth::require_any(&state, &auth::DOCUMENT_ROLES)?;
    document_service::save_host_file(&state.db_path, &actor, &PathBuf::from(path), &input)
}

#[tauri::command]
pub fn list_patient_documents(patient_id: i64, kind: Option<String>, state: State<'_, AppState>) -> Result<Vec<SavedDocument>, AppError> {
    let actor = auth::require_any(&state, &auth::DOCUMENT_ROLES)?;
    document_service::list_patient_documents(&state.db_path, &actor, patient_id, kind.as_deref())
}

#[tauri::command]
pub fn list_visit_documents(visit_id: i64, state: State<'_, AppState>) -> Result<Vec<SavedDocument>, AppError> {
    let actor = auth::require_any(&state, &auth::DOCUMENT_ROLES)?;
    document_service::list_visit_documents(&state.db_path, &actor, visit_id)
}

/// Desktop host only: the absolute path the system viewer opens.
#[tauri::command]
pub fn get_document_path(document_id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    let actor = auth::require_any(&state, &auth::DOCUMENT_ROLES)?;
    let (_, path) = document_service::document_path(&state.db_path, &actor, document_id)?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn delete_document(document_id: i64, state: State<'_, AppState>) -> Result<(), AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    document_service::delete_document(&state.db_path, &actor, document_id)
}

/// The newest documents the actor may read, across patients (phone home card).
#[tauri::command]
pub fn list_recent_documents(limit: Option<i64>, state: State<'_, AppState>) -> Result<Vec<RecentDocument>, AppError> {
    let actor = auth::require_any(&state, &auth::DOCUMENT_ROLES)?;
    document_service::list_recent_documents(&state.db_path, &actor, limit)
}
