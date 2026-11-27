use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::lab::{
    CreateLabOrder, CreateLabTest, LabOrder, LabOrderItem, LabOrderSummary, LabTest,
    RecordLabResult, RefuseLabItem, SetLabOrderStatus, UpdateLabTest,
};
use crate::services::lab_service;

#[tauri::command]
pub fn list_lab_tests(state: State<'_, AppState>) -> Result<Vec<LabTest>, AppError> {
    auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::list_tests(&state.db_path, false)
}

#[tauri::command]
pub fn create_lab_test(
    input: CreateLabTest,
    state: State<'_, AppState>,
) -> Result<LabTest, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    lab_service::create_test(&state.db_path, input)
}

#[tauri::command]
pub fn update_lab_test(
    id: i64,
    input: UpdateLabTest,
    state: State<'_, AppState>,
) -> Result<LabTest, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    lab_service::update_test(&state.db_path, id, input)
}

#[tauri::command]
pub fn list_lab_orders(state: State<'_, AppState>) -> Result<Vec<LabOrderSummary>, AppError> {
    auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::list_orders(&state.db_path)
}

#[tauri::command]
pub fn list_visit_lab_orders(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<LabOrder>, AppError> {
    auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::list_visit_orders(&state.db_path, visit_id)
}

#[tauri::command]
pub fn list_patient_lab_orders(
    patient_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<LabOrder>, AppError> {
    auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::list_patient_orders(&state.db_path, patient_id)
}

#[tauri::command]
pub fn get_lab_order(id: i64, state: State<'_, AppState>) -> Result<LabOrder, AppError> {
    auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::get_order(&state.db_path, id)
}

#[tauri::command]
pub fn create_lab_order(
    input: CreateLabOrder,
    state: State<'_, AppState>,
) -> Result<LabOrder, AppError> {
    auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    lab_service::create_order(&state.db_path, input)
}

#[tauri::command]
pub fn set_lab_order_status(
    id: i64,
    input: SetLabOrderStatus,
    state: State<'_, AppState>,
) -> Result<LabOrder, AppError> {
    auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::set_order_status(&state.db_path, id, input)
}

#[tauri::command]
pub fn record_lab_result(
    id: i64,
    input: RecordLabResult,
    state: State<'_, AppState>,
) -> Result<LabOrderItem, AppError> {
    auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::record_result(&state.db_path, id, input)
}

#[tauri::command]
pub fn refuse_lab_item(
    id: i64,
    input: RefuseLabItem,
    state: State<'_, AppState>,
) -> Result<LabOrderItem, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::refuse_item(&state.db_path, id, input, &actor.username)
}
