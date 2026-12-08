//! QR attendance commands (thin): the station issues codes, anyone scans or
//! types one, admins decide override requests.

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::qr_attendance::{
    AttendanceState, DecideOverride, IssueQrToken, ListOverrides, OverrideRequest, QrSettings, QrToken,
    RequestOverride, ScanQr, ScanResult,
};
use crate::services::{qr_attendance_service as qr, session_service};

#[tauri::command]
pub fn issue_attendance_qr(input: IssueQrToken, state: State<'_, AppState>) -> Result<QrToken, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    qr::issue_qr_token(&state.db_path, &actor, &input.device_id)
}

#[tauri::command]
pub fn scan_attendance_qr(input: ScanQr, state: State<'_, AppState>) -> Result<ScanResult, AppError> {
    let actor = auth::require_any(&state, &auth::ALL_ROLES)?;
    let ip = session_service::client_ip(&state)?;
    qr::scan(&state.db_path, Some(&state.events), &actor, input, ip)
}

#[tauri::command]
pub fn get_my_attendance_state(state: State<'_, AppState>) -> Result<AttendanceState, AppError> {
    let actor = auth::require_any(&state, &auth::ALL_ROLES)?;
    qr::attendance_state(&state.db_path, actor.id)
}

#[tauri::command]
pub fn get_attendance_qr_settings(state: State<'_, AppState>) -> Result<QrSettings, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    qr::settings(&state.db_path)
}

#[tauri::command]
pub fn request_attendance_override(
    input: RequestOverride,
    state: State<'_, AppState>,
) -> Result<OverrideRequest, AppError> {
    let actor = auth::require_any(&state, &auth::ALL_ROLES)?;
    qr::request_override(&state.db_path, &state.events, &actor, input)
}

#[tauri::command]
pub fn cancel_attendance_override(id: i64, state: State<'_, AppState>) -> Result<(), AppError> {
    let actor = auth::require_any(&state, &auth::ALL_ROLES)?;
    qr::cancel_override(&state.db_path, &actor, id)
}

#[tauri::command]
pub fn list_attendance_overrides(
    input: Option<ListOverrides>,
    state: State<'_, AppState>,
) -> Result<Vec<OverrideRequest>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    qr::list_overrides(&state.db_path, input.unwrap_or_default())
}

#[tauri::command]
pub fn decide_attendance_override(
    input: DecideOverride,
    state: State<'_, AppState>,
) -> Result<OverrideRequest, AppError> {
    let admin = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    let ip = session_service::client_ip(&state)?;
    qr::decide_override(&state.db_path, &state.events, &admin, input, ip)
}
