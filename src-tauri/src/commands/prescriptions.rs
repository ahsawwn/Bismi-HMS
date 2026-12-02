use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::prescription::{CreatePrescription, PrescriptionDetail, UpdatePrescription};
use crate::services::prescription_print::{self, PrescriptionPrint};
use crate::services::prescription_service;

#[tauri::command]
pub fn list_prescriptions(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<PrescriptionDetail>, AppError> {
    let actor = auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::list_for_visit_for(&state.db_path, visit_id, &actor)
}

#[tauri::command]
pub fn list_patient_prescriptions(
    patient_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<PrescriptionDetail>, AppError> {
    let actor = auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::list_for_patient_for(&state.db_path, patient_id, &actor)
}

#[tauri::command]
pub fn get_prescription(
    id: i64,
    state: State<'_, AppState>,
) -> Result<PrescriptionDetail, AppError> {
    let actor = auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::get_for(&state.db_path, id, &actor)
}

#[tauri::command]
pub fn create_prescription(
    input: CreatePrescription,
    state: State<'_, AppState>,
) -> Result<PrescriptionDetail, AppError> {
    let actor = auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::create(&state.db_path, input, &actor)
}

#[tauri::command]
pub fn update_prescription(
    id: i64,
    input: UpdatePrescription,
    state: State<'_, AppState>,
) -> Result<PrescriptionDetail, AppError> {
    let actor = auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::update(&state.db_path, id, input, &actor)
}

#[tauri::command]
pub fn delete_prescription(id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    prescription_service::delete(&state.db_path, id, &actor)
}

/// Data for the A4 prescription template (newest prescription on the visit).
#[tauri::command]
pub fn get_prescription_print_data(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<PrescriptionPrint, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    prescription_print::data(&state.db_path, &actor, visit_id)
}
