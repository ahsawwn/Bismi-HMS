use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::visit::{
    CreateVisit, CreateVisitCharge, SetVisitStatus, Visit, VisitCharge, VisitDetailResponse,
    VisitListResponse,
};
use crate::services::visit_service;

#[tauri::command]
pub fn list_visits(
    shift_id: Option<i64>,
    state: State<'_, AppState>,
) -> Result<VisitListResponse, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    visit_service::list_for(&state.db_path, shift_id, &actor)
}

#[tauri::command]
pub fn get_visit(id: i64, state: State<'_, AppState>) -> Result<VisitDetailResponse, AppError> {
    let actor = auth::require_any(&state, &auth::CLINICAL_READ_ROLES)?;
    visit_service::get_for(&state.db_path, id, &actor)
}

#[tauri::command]
pub fn create_visit(input: CreateVisit, state: State<'_, AppState>) -> Result<Visit, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    visit_service::create(&state.db_path, input)
}

#[tauri::command]
pub fn set_visit_status(
    id: i64,
    input: SetVisitStatus,
    state: State<'_, AppState>,
) -> Result<Visit, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    visit_service::set_status(
        &state.db_path,
        id,
        input,
        Some(&actor.username),
    )
}

#[tauri::command]
pub fn add_visit_charge(
    input: CreateVisitCharge,
    state: State<'_, AppState>,
) -> Result<VisitCharge, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    visit_service::add_charge(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn delete_visit_charge(id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    visit_service::delete_charge(&state.db_path, id, &actor.username)
}

#[tauri::command]
pub fn delete_visit(id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    visit_service::delete_visit_as_admin(&state.db_path, id, &actor.username)
}
