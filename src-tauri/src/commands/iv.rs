use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::ipd::Admission;
use crate::models::iv::{ConvertIvToIpd, CreateIvRecording, IvAdditive, IvFluid, IvRecording, WardIvOrder};
use crate::services::iv_service;
use crate::services::reports::pdf::iv_slip::{self, IvSlip};

#[tauri::command]
pub fn create_iv_recording(
    input: CreateIvRecording,
    state: State<'_, AppState>,
) -> Result<IvRecording, AppError> {
    let actor = auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    iv_service::create(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn list_iv_fluids(state: State<'_, AppState>) -> Result<Vec<IvFluid>, AppError> {
    auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    iv_service::list_fluids(&state.db_path)
}

#[tauri::command]
pub fn list_iv_additives(state: State<'_, AppState>) -> Result<Vec<IvAdditive>, AppError> {
    auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    iv_service::list_additives(&state.db_path)
}

#[tauri::command]
pub fn list_doctor_active_iv_orders(
    state: State<'_, AppState>,
) -> Result<Vec<WardIvOrder>, AppError> {
    let actor = auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    iv_service::active_for_doctor(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_pending_iv_recordings(
    state: State<'_, AppState>,
) -> Result<Vec<IvRecording>, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    iv_service::pending(&state.db_path)
}

#[tauri::command]
pub fn list_visit_iv_recordings(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<IvRecording>, AppError> {
    auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    iv_service::for_visit(&state.db_path, visit_id)
}

#[tauri::command]
pub fn convert_iv_to_ipd(
    input: ConvertIvToIpd,
    state: State<'_, AppState>,
) -> Result<Admission, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    iv_service::convert_to_ipd(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn list_patient_iv_recordings(
    patient_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<IvRecording>, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    iv_service::for_patient(&state.db_path, patient_id, &actor)
}

#[tauri::command]
pub fn get_iv_slip_data(visit_id: i64, state: State<'_, AppState>) -> Result<IvSlip, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    iv_slip::data(&state.db_path, &actor, visit_id)
}

#[tauri::command]
pub fn generate_iv_slip_pdf(visit_id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    Ok(iv_slip::generate(&state.db_path, visit_id)?
        .to_string_lossy()
        .into_owned())
}
