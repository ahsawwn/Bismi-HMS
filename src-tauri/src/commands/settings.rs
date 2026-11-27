use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::services::{backup_service, settings_service};

#[tauri::command]
pub fn list_settings(state: State<'_, AppState>) -> Result<Vec<(String, String)>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    settings_service::all(&state.db_path)
}

#[tauri::command]
pub fn set_setting(
    key: String,
    value: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let user = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    backup_service::set_setting(&state.db_path, &key, &value, Some(&user.username))
}
