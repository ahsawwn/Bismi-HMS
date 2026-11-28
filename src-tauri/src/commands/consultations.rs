use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::consultation::{Consultation, PrintReadiness, SaveConsultation};
use crate::services::consultation_service;

#[tauri::command]
pub fn get_consultation(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<Option<Consultation>, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    consultation_service::get_for(&state.db_path, visit_id, &actor)
}

#[tauri::command]
pub fn save_consultation(
    input: SaveConsultation,
    state: State<'_, AppState>,
) -> Result<Consultation, AppError> {
    let actor = auth::require_any(&state, &auth::CONSULT_ROLES)?;
    consultation_service::save(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn get_print_readiness(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<PrintReadiness, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    consultation_service::readiness_for(&state.db_path, visit_id, &actor)
}
