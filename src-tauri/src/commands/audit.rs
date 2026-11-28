use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::audit_log::{AuditFilter, AuditLog};
use crate::services::audit_service;

#[tauri::command]
pub fn list_audit_log(state: State<'_, AppState>) -> Result<Vec<AuditLog>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    audit_service::list(&state.db_path)
}

#[tauri::command]
pub fn search_audit_log(
    input: AuditFilter,
    state: State<'_, AppState>,
) -> Result<Vec<AuditLog>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    audit_service::search(&state.db_path, input)
}
