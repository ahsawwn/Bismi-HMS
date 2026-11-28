use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::owner::OwnerOps;
use crate::services::owner_service;

#[tauri::command]
pub fn get_owner_ops(state: State<'_, AppState>) -> Result<OwnerOps, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    owner_service::ops(&state.db_path)
}
