use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::patient::{CreatePatient, Patient, PatientSummary, UpdatePatient};
use crate::services::patient_service;

#[tauri::command]
pub fn list_patients(state: State<'_, AppState>) -> Result<Vec<PatientSummary>, AppError> {
    auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    patient_service::list(&state.db_path)
}

#[tauri::command]
pub fn search_patients(
    query: String,
    state: State<'_, AppState>,
) -> Result<Vec<Patient>, AppError> {
    auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    patient_service::search(&state.db_path, &query)
}

#[tauri::command]
pub fn get_patient(id: i64, state: State<'_, AppState>) -> Result<Patient, AppError> {
    auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    patient_service::get(&state.db_path, id)
}

#[tauri::command]
pub fn create_patient(
    input: CreatePatient,
    state: State<'_, AppState>,
) -> Result<Patient, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    patient_service::create_from_desk(&state.db_path, input)
}

#[tauri::command]
pub fn update_patient(
    id: i64,
    input: UpdatePatient,
    state: State<'_, AppState>,
) -> Result<Patient, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    patient_service::update(&state.db_path, id, input)
}
