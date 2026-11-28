use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::notification::DoctorNotification;
use crate::services::notification_service;

#[tauri::command]
pub fn list_doctor_notifications(
    state: State<'_, AppState>,
) -> Result<Vec<DoctorNotification>, AppError> {
    let actor = auth::require_any(&state, &auth::DOCTOR_READ_ROLES)?;
    notification_service::list_for(&state.db_path, &actor)
}

#[tauri::command]
pub fn mark_doctor_notification_read(
    id: i64,
    state: State<'_, AppState>,
) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::DOCTOR_READ_ROLES)?;
    notification_service::mark_read(&state.db_path, &actor, id)
}
