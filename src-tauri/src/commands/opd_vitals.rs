use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::nursing::VitalsInput;
use crate::models::opd_vitals::{OpdVitalsQueueRow, OpdVitalsRequirement, VisitVitals};
use crate::models::settings::VitalsThresholds;
use crate::services::{opd_vitals_service, settings_service};

#[tauri::command]
pub fn record_opd_vitals(
    visit_id: i64,
    vitals: VitalsInput,
    state: State<'_, AppState>,
) -> Result<VisitVitals, AppError> {
    // Union, not a replacement: nurses keep recording; a doctor now also can.
    let actor = auth::require_any(&state, &auth::OPD_VITALS_RECORD_ROLES)?;
    opd_vitals_service::record(&state.db_path, &actor, visit_id, vitals)
}

#[tauri::command]
pub fn get_opd_vitals_requirement(
    state: State<'_, AppState>,
) -> Result<OpdVitalsRequirement, AppError> {
    auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    settings_service::opd_vitals_requirement(&state.db_path)
}

#[tauri::command]
pub fn get_visit_vitals(visit_id: i64, state: State<'_, AppState>) -> Result<Vec<VisitVitals>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    opd_vitals_service::list_for_visit(&state.db_path, &actor, visit_id)
}

#[tauri::command]
pub fn get_today_opd_vitals_queue(state: State<'_, AppState>) -> Result<Vec<OpdVitalsQueueRow>, AppError> {
    auth::require_any(&state, &auth::NURSING_ROLES)?;
    opd_vitals_service::today_queue(&state.db_path)
}

#[tauri::command]
pub fn list_patient_vitals(patient_id: i64, state: State<'_, AppState>) -> Result<Vec<VisitVitals>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    opd_vitals_service::list_for_patient(&state.db_path, &actor, patient_id)
}

#[tauri::command]
pub fn get_vitals_thresholds(state: State<'_, AppState>) -> Result<VitalsThresholds, AppError> {
    auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    settings_service::vitals_thresholds(&state.db_path)
}
