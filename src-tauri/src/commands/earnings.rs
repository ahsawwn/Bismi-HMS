//! Doctor/staff shares: admin config and day view, everyone's own earnings.

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::earnings::{
    Compensation, DayEarnings, EarningsRow, EarningsVisit, MyEarnings, SaveDoctorCompensation,
    SaveStaffCompensation,
};
use crate::services::earnings_service;

const VIEW: &str = "view_reports_financial";

#[tauri::command]
pub fn get_doctor_compensation(doctor_id: i64, state: State<'_, AppState>) -> Result<Compensation, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    earnings_service::doctor_compensation(&state.db_path, doctor_id)
}

#[tauri::command]
pub fn save_doctor_compensation(
    doctor_id: i64,
    input: SaveDoctorCompensation,
    state: State<'_, AppState>,
) -> Result<Compensation, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    earnings_service::save_doctor_compensation(&state.db_path, doctor_id, input, &actor.username)
}

#[tauri::command]
pub fn get_staff_compensation(staff_id: i64, state: State<'_, AppState>) -> Result<Compensation, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    earnings_service::staff_compensation(&state.db_path, staff_id)
}

#[tauri::command]
pub fn save_staff_compensation(
    staff_id: i64,
    input: SaveStaffCompensation,
    state: State<'_, AppState>,
) -> Result<Compensation, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    earnings_service::save_staff_compensation(&state.db_path, staff_id, input, &actor.username)
}

#[tauri::command]
pub fn get_all_earnings_for_date(date: Option<String>, state: State<'_, AppState>) -> Result<DayEarnings, AppError> {
    auth::require_with(&state, &auth::ADMIN_ONLY, VIEW)?;
    earnings_service::all_for_date(&state.db_path, date.as_deref())
}

#[tauri::command]
pub fn get_doctor_earnings_range(
    doctor_id: i64,
    from: Option<String>,
    to: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<EarningsRow>, AppError> {
    auth::require_with(&state, &auth::ADMIN_ONLY, VIEW)?;
    earnings_service::doctor_range(&state.db_path, doctor_id, from.as_deref(), to.as_deref())
}

#[tauri::command]
pub fn get_earnings_visits(
    subject_type: String,
    subject_id: i64,
    date: String,
    state: State<'_, AppState>,
) -> Result<Vec<EarningsVisit>, AppError> {
    auth::require_with(&state, &auth::ADMIN_ONLY, VIEW)?;
    earnings_service::visits_for(&state.db_path, &subject_type, subject_id, &date, false)
}

#[tauri::command]
pub fn get_my_earnings(
    from: Option<String>,
    to: Option<String>,
    state: State<'_, AppState>,
) -> Result<MyEarnings, AppError> {
    let actor = auth::require_any(&state, &auth::ALL_ROLES)?;
    earnings_service::my_earnings(&state.db_path, &actor, from.as_deref(), to.as_deref())
}

#[tauri::command]
pub fn get_my_earnings_visits(date: String, state: State<'_, AppState>) -> Result<Vec<EarningsVisit>, AppError> {
    let actor = auth::require_any(&state, &auth::ALL_ROLES)?;
    earnings_service::my_visits(&state.db_path, &actor, &date)
}
