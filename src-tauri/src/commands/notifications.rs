use tauri::{AppHandle, State};

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::notification::{
    AppNotification, CallRoleInput, CallStaffInput, CallTarget, DoctorNotification,
    NotificationListQuery, RoleCallSent,
};
use crate::models::patient::{PatientCard, PatientLookup};
use crate::services::{
    native_notification_service, notification_center_service, notification_service,
    patient_lookup_service,
};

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

#[tauri::command]
pub fn list_notifications(
    limit: Option<i64>,
    before_id: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<AppNotification>, AppError> {
    let actor = auth::require_authenticated(&state)?;
    notification_center_service::list(
        &state.db_path,
        &actor,
        NotificationListQuery { limit, before_id },
    )
}

#[tauri::command]
pub fn notification_unread_count(state: State<'_, AppState>) -> Result<i64, AppError> {
    let actor = auth::require_authenticated(&state)?;
    notification_center_service::unread_count(&state.db_path, &actor)
}

#[tauri::command]
pub fn mark_notification_read(id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_authenticated(&state)?;
    notification_center_service::mark_read(&state.db_path, &actor, id)
}

#[tauri::command]
pub fn list_call_targets(state: State<'_, AppState>) -> Result<Vec<CallTarget>, AppError> {
    let actor = auth::require_any(&state, &auth::CALL_ROLES)?;
    notification_center_service::call_targets(&state.db_path, &actor)
}

#[tauri::command]
pub fn call_staff(
    input: CallStaffInput,
    state: State<'_, AppState>,
) -> Result<AppNotification, AppError> {
    let actor = auth::require_any(&state, &auth::CALL_ROLES)?;
    notification_center_service::call_staff(&state.db_path, &state.events, &actor, input)
}

#[tauri::command]
pub fn call_role(
    input: CallRoleInput,
    state: State<'_, AppState>,
) -> Result<RoleCallSent, AppError> {
    let actor = auth::require_any(&state, &auth::CALL_ROLES)?;
    notification_center_service::call_role(&state.db_path, &state.events, &actor, input)
}

/// The phone patient lookup (doctor, admin, reception); lives beside the call commands.
#[tauri::command]
pub fn lookup_patients(
    query: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<PatientCard>, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    patient_lookup_service::lookup_patients(&state.db_path, &actor, query.as_deref().unwrap_or(""))
}

#[tauri::command]
pub fn get_patient_lookup(
    patient_id: i64,
    state: State<'_, AppState>,
) -> Result<PatientLookup, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    patient_lookup_service::get_patient_lookup(&state.db_path, &actor, patient_id)
}

/// Device-local: starts or stops Android's background notification listener.
/// No AppState/role check; see `native_notification_service`.
#[tauri::command]
pub async fn set_notification_listener(app: AppHandle, enabled: bool) -> Result<bool, AppError> {
    native_notification_service::set_listener(&app, enabled).await
}
