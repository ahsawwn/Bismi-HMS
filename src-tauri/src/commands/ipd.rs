use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::ipd::{
    Admission, Bed, BedTransfer, CreateAdmission, CreateBed, CreateWard, DischargeAdmission,
    IpdSummary, TransferAdmission, UpdateBed, UpdateWard, Ward,
};
use crate::services::ipd_service;

#[tauri::command]
pub fn list_wards(state: State<'_, AppState>) -> Result<Vec<Ward>, AppError> {
    auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    ipd_service::list_wards(&state.db_path)
}

#[tauri::command]
pub fn create_ward(input: CreateWard, state: State<'_, AppState>) -> Result<Ward, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    ipd_service::create_ward(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn update_ward(
    id: i64,
    input: UpdateWard,
    state: State<'_, AppState>,
) -> Result<Ward, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    ipd_service::update_ward(&state.db_path, id, input, &actor.username)
}

#[tauri::command]
pub fn list_beds(state: State<'_, AppState>) -> Result<Vec<Bed>, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    ipd_service::list_beds(&state.db_path, &actor)
}

#[tauri::command]
pub fn create_bed(input: CreateBed, state: State<'_, AppState>) -> Result<Bed, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    ipd_service::create_bed(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn update_bed(id: i64, input: UpdateBed, state: State<'_, AppState>) -> Result<Bed, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    ipd_service::update_bed(&state.db_path, id, input, &actor.username)
}

#[tauri::command]
pub fn list_admissions(state: State<'_, AppState>) -> Result<Vec<Admission>, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    ipd_service::list_admissions(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_bed_transfers(state: State<'_, AppState>) -> Result<Vec<BedTransfer>, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    ipd_service::list_transfers_for(&state.db_path, &actor)
}

#[tauri::command]
pub fn get_ipd_summary(state: State<'_, AppState>) -> Result<IpdSummary, AppError> {
    auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    ipd_service::summary(&state.db_path)
}

#[tauri::command]
pub fn admit_patient(
    input: CreateAdmission,
    state: State<'_, AppState>,
) -> Result<Admission, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    ipd_service::admit(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn discharge_patient(
    id: i64,
    input: DischargeAdmission,
    state: State<'_, AppState>,
) -> Result<Admission, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    ipd_service::discharge(&state.db_path, id, input, &actor.username)
}

#[tauri::command]
pub fn transfer_patient(
    id: i64,
    input: TransferAdmission,
    state: State<'_, AppState>,
) -> Result<Admission, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    ipd_service::transfer(&state.db_path, id, input, &actor.username)
}
