use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::iv::IvRecording;
use crate::models::nursing::{
    AdmissionDetail, AdmissionNote, AdmissionOrders, NurseWard, Vitals, VitalsInput,
    WardAdmission, WardBed,
};
use crate::services::nursing_service;

#[tauri::command]
pub fn list_nurse_wards(state: State<'_, AppState>) -> Result<Vec<NurseWard>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::list_wards(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_ward_beds(ward_id: i64, state: State<'_, AppState>) -> Result<Vec<WardBed>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::list_ward_beds(&state.db_path, &actor, ward_id)
}

#[tauri::command]
pub fn list_ward_admissions(
    ward_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<WardAdmission>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::list_ward_admissions(&state.db_path, &actor, ward_id)
}

#[tauri::command]
pub fn get_admission_detail(
    admission_id: i64,
    state: State<'_, AppState>,
) -> Result<AdmissionDetail, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    nursing_service::get_admission_detail(&state.db_path, &actor, admission_id)
}

#[tauri::command]
pub fn record_vitals(
    admission_id: i64,
    vitals: VitalsInput,
    state: State<'_, AppState>,
) -> Result<Vitals, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::record_vitals(&state.db_path, &actor, admission_id, vitals)
}

#[tauri::command]
pub fn list_vitals(
    admission_id: i64,
    limit: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<Vitals>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    nursing_service::list_vitals(&state.db_path, &actor, admission_id, limit)
}

#[tauri::command]
pub fn list_active_iv_orders(
    admission_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<IvRecording>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::list_active_iv_orders(&state.db_path, &actor, admission_id)
}

#[tauri::command]
pub fn get_admission_orders(
    admission_id: i64,
    state: State<'_, AppState>,
) -> Result<AdmissionOrders, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::admission_orders(&state.db_path, &actor, admission_id)
}

#[tauri::command]
pub fn update_iv_status(
    iv_order_id: i64,
    status: String,
    state: State<'_, AppState>,
) -> Result<IvRecording, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::update_iv_status(&state.db_path, &actor, iv_order_id, &status)
}

#[tauri::command]
pub fn list_admission_notes(
    admission_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<AdmissionNote>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    nursing_service::list_admission_notes(&state.db_path, &actor, admission_id)
}

#[tauri::command]
pub fn add_admission_note(
    admission_id: i64,
    note: String,
    state: State<'_, AppState>,
) -> Result<AdmissionNote, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_NOTE_ROLES)?;
    nursing_service::add_admission_note(&state.db_path, &actor, admission_id, &note)
}
