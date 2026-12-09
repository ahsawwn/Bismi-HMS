use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::patient::{
    DeskPatient, DeskPatientUpdate, IdentityMatches, ImportPatients, ImportReport, OpenVisit, Patient,
    PatientHistory, PatientSummary,
};
use crate::services::{patient_service, patient_summary_service};

#[tauri::command]
pub fn list_patients(state: State<'_, AppState>) -> Result<Vec<PatientSummary>, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    patient_service::list_for(&state.db_path, &actor)
}

#[tauri::command]
pub fn search_patients(
    query: String,
    state: State<'_, AppState>,
) -> Result<Vec<Patient>, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    patient_service::search_for(&state.db_path, &query, &actor)
}

#[tauri::command]
pub fn get_patient(id: i64, state: State<'_, AppState>) -> Result<Patient, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    patient_service::get_for(&state.db_path, id, &actor)
}

#[tauri::command]
pub fn create_patient(
    input: DeskPatient,
    state: State<'_, AppState>,
) -> Result<Patient, AppError> {
    let actor = auth::require_with(&state, &auth::DESK_ROLES, "edit_patients")?;
    patient_service::create_from_desk(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn update_patient(
    id: i64,
    input: DeskPatientUpdate,
    state: State<'_, AppState>,
) -> Result<Patient, AppError> {
    let actor = auth::require_with(&state, &auth::DESK_ROLES, "edit_patients")?;
    patient_service::update(&state.db_path, &actor, id, input)
}

#[tauri::command]
pub fn check_patient_identity(
    cnic: Option<String>,
    phone: Option<String>,
    exclude_id: Option<i64>,
    state: State<'_, AppState>,
) -> Result<IdentityMatches, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    patient_service::check_identity(&state.db_path, cnic.as_deref(), phone.as_deref(), exclude_id)
}

#[tauri::command]
pub fn list_recent_patients(
    today_only: bool,
    state: State<'_, AppState>,
) -> Result<Vec<Patient>, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    patient_service::recent_for(&state.db_path, &actor, today_only)
}

#[tauri::command]
pub fn get_patient_history(
    patient_id: i64,
    state: State<'_, AppState>,
) -> Result<PatientHistory, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    patient_service::history_for(&state.db_path, patient_id, &actor)
}

#[tauri::command]
pub fn get_patient_open_visit(
    patient_id: i64,
    state: State<'_, AppState>,
) -> Result<Option<OpenVisit>, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    patient_service::open_visit(&state.db_path, patient_id)
}

#[tauri::command]
pub fn import_patients(
    input: ImportPatients,
    state: State<'_, AppState>,
) -> Result<ImportReport, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    patient_service::import(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn generate_patient_summary(
    patient_id: i64,
    state: State<'_, AppState>,
) -> Result<std::path::PathBuf, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    patient_summary_service::generate(&state.db_path, patient_id)
}
