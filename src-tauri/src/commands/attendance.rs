use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::attendance::{
    Attendance, AttendanceRange, AttendanceRecord, AttendanceRosterRow, CheckOut,
    CreateShiftCloseOtp, ShiftCloseOtp,
};
use crate::services::{attendance_service, otp_service, session_service};

#[tauri::command]
pub fn check_in(state: State<'_, AppState>) -> Result<Attendance, AppError> {
    let user = auth::require_authenticated(&state)?;
    attendance_service::check_in(&state.db_path, &user, session_service::client_ip(&state)?)
}

#[tauri::command]
pub fn check_out(input: CheckOut, state: State<'_, AppState>) -> Result<Attendance, AppError> {
    let user = auth::require_authenticated(&state)?;
    let ip = session_service::client_ip(&state)?;
    attendance_service::check_out(&state.db_path, &user, &input.otp_code, ip)
}

#[tauri::command]
pub fn get_my_attendance(state: State<'_, AppState>) -> Result<Option<Attendance>, AppError> {
    let user = auth::require_authenticated(&state)?;
    attendance_service::get_today(&state.db_path, user.id)
}

#[tauri::command]
pub fn attendance_roster(state: State<'_, AppState>) -> Result<Vec<AttendanceRosterRow>, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    attendance_service::roster(&state.db_path)
}

#[tauri::command]
pub fn list_attendance(
    input: AttendanceRange,
    state: State<'_, AppState>,
) -> Result<Vec<AttendanceRecord>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    attendance_service::list_for_date_range(&state.db_path, input)
}

#[tauri::command]
pub fn create_shift_close_otp(
    input: CreateShiftCloseOtp,
    state: State<'_, AppState>,
) -> Result<ShiftCloseOtp, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    otp_service::create_shift_close_otp(&state.db_path, &actor, input.user_id)
}
