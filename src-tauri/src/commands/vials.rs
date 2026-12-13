//! Sample tubes: catalogue, per-test tubes, collection and external dispatch.

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::vial::{
    CollectionRequirements, CreateDispatch, DispatchPayment, ExternalDispatch, RecordCollection, SaveVialType, TestVial,
    VialType, VisitVial,
};
use crate::services::vial_service::{self, collection, dispatch};

#[tauri::command]
pub fn list_vial_types(include_inactive: Option<bool>, state: State<'_, AppState>) -> Result<Vec<VialType>, AppError> {
    auth::require_authenticated(&state)?;
    vial_service::list_types(&state.db_path, include_inactive.unwrap_or(false))
}

#[tauri::command]
pub fn save_vial_type(id: Option<i64>, input: SaveVialType, state: State<'_, AppState>) -> Result<VialType, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    vial_service::save_type(&state.db_path, &actor, id, input)
}

#[tauri::command]
pub fn get_lab_test_vials(lab_test_id: i64, state: State<'_, AppState>) -> Result<Vec<TestVial>, AppError> {
    auth::require_authenticated(&state)?;
    vial_service::test_vials(&state.db_path, lab_test_id)
}

#[tauri::command]
pub fn set_lab_test_vials(
    lab_test_id: i64,
    vials: Vec<TestVial>,
    state: State<'_, AppState>,
) -> Result<Vec<TestVial>, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    vial_service::set_test_vials(&state.db_path, &actor, lab_test_id, vials)
}

#[tauri::command]
pub fn get_vial_requirements(visit_id: i64, state: State<'_, AppState>) -> Result<CollectionRequirements, AppError> {
    auth::require_any(&state, &auth::VIAL_ROLES)?;
    collection::requirements(&state.db_path, visit_id)
}

#[tauri::command]
pub fn record_vial_collection(input: RecordCollection, state: State<'_, AppState>) -> Result<CollectionRequirements, AppError> {
    let actor = auth::require_any(&state, &auth::VIAL_ROLES)?;
    collection::record(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn reject_vial(id: i64, reason: String, state: State<'_, AppState>) -> Result<VisitVial, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    collection::reject(&state.db_path, &actor, id, &reason)
}

#[tauri::command]
pub fn list_order_vials(lab_order_id: i64, state: State<'_, AppState>) -> Result<Vec<VisitVial>, AppError> {
    auth::require_any(&state, &auth::VIAL_READ_ROLES)?;
    collection::for_order(&state.db_path, lab_order_id)
}

#[tauri::command]
pub fn list_vials_awaiting_dispatch(state: State<'_, AppState>) -> Result<Vec<VisitVial>, AppError> {
    auth::require_any(&state, &auth::VIAL_ROLES)?;
    dispatch::awaiting(&state.db_path)
}

#[tauri::command]
pub fn list_external_dispatches(status: Option<String>, state: State<'_, AppState>) -> Result<Vec<ExternalDispatch>, AppError> {
    let actor = auth::require_any(&state, &auth::VIAL_ROLES)?;
    dispatch::list(&state.db_path, &actor, status)
}

#[tauri::command]
pub fn create_external_dispatch(input: CreateDispatch, state: State<'_, AppState>) -> Result<ExternalDispatch, AppError> {
    let actor = auth::require_any(&state, &auth::VIAL_ROLES)?;
    dispatch::create(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn mark_dispatch_received(id: i64, state: State<'_, AppState>) -> Result<ExternalDispatch, AppError> {
    let actor = auth::require_any(&state, &auth::VIAL_ROLES)?;
    dispatch::finish(&state.db_path, &actor, id, "received")
}

#[tauri::command]
pub fn cancel_external_dispatch(id: i64, state: State<'_, AppState>) -> Result<ExternalDispatch, AppError> {
    let actor = auth::require_any(&state, &auth::VIAL_ROLES)?;
    dispatch::finish(&state.db_path, &actor, id, "cancelled")
}

#[tauri::command]
pub fn list_lab_external_costs(state: State<'_, AppState>) -> Result<Vec<vial_service::costs::ExternalCost>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    vial_service::costs::list(&state.db_path)
}

#[tauri::command]
pub fn set_lab_test_external_cost(
    lab_test_id: i64,
    external_cost_paise: i64,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    vial_service::costs::set(&state.db_path, &actor, lab_test_id, external_cost_paise)
}

#[tauri::command]
pub fn record_dispatch_payment(
    id: i64,
    input: DispatchPayment,
    state: State<'_, AppState>,
) -> Result<ExternalDispatch, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    dispatch::pay(&state.db_path, &actor, id, input)
}
