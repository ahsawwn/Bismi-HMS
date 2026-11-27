use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::prescription::{
    CreatePrescription, PrescriptionDetail, UpdatePrescription,
};
use crate::services::prescription_service;

#[tauri::command]
pub fn list_prescriptions(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<PrescriptionDetail>, AppError> {
    auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::list_for_visit(&state.db_path, visit_id)
}

#[tauri::command]
pub fn list_patient_prescriptions(
    patient_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<PrescriptionDetail>, AppError> {
    auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::list_for_patient(&state.db_path, patient_id)
}

#[tauri::command]
pub fn get_prescription(
    id: i64,
    state: State<'_, AppState>,
) -> Result<PrescriptionDetail, AppError> {
    auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::get(&state.db_path, id)
}

#[tauri::command]
pub fn create_prescription(
    input: CreatePrescription,
    state: State<'_, AppState>,
) -> Result<PrescriptionDetail, AppError> {
    auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::create(&state.db_path, input)
}

#[tauri::command]
pub fn update_prescription(
    id: i64,
    input: UpdatePrescription,
    state: State<'_, AppState>,
) -> Result<PrescriptionDetail, AppError> {
    auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::update(&state.db_path, id, input)
}

#[tauri::command]
pub fn delete_prescription(
    id: i64,
    state: State<'_, AppState>,
) -> Result<bool, AppError> {
    auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::delete(&state.db_path, id)
}
