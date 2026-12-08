use std::path::PathBuf;

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::backup::RestoreResult;
use crate::services::backup_service;

#[tauri::command]
pub fn backup_database(
    destination: String,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let user = auth::require_with(&state, &auth::ADMIN_ONLY, "backup_restore")?;
    let path = backup_service::backup(
        &state.db_path,
        &PathBuf::from(destination),
        Some(&user.username),
    )?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn restore_database(
    source: String,
    state: State<'_, AppState>,
) -> Result<RestoreResult, AppError> {
    let user = auth::require_with(&state, &auth::ADMIN_ONLY, "backup_restore")?;
    backup_service::restore(&state.db_path, &PathBuf::from(source), Some(&user.username))
}
