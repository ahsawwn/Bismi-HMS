use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::lab::{
    BulkLabTestResult, BulkLabTestUpdate, LabSeedResult,
    CreateLabOrder, CreateLabProfile, CreateLabTest, LabOrder, LabOrderItem, LabOrderSummary,
    LabProfile, LabTest, RecordLabResult, ReportLabHistory, RefuseLabItem, SetLabOrderStatus, SetLabTestPrice,
    UpdateLabProfile, UpdateLabTest,
};
use crate::models::lab_intake::{LabIntakeResult, NewLabIntake};
use crate::services::{lab_intake_service, lab_service};

#[tauri::command]
pub fn list_lab_tests(state: State<'_, AppState>) -> Result<Vec<LabTest>, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::list_tests_for(&state.db_path, false, &actor)
}

#[tauri::command]
pub fn create_lab_test(
    input: CreateLabTest,
    state: State<'_, AppState>,
) -> Result<LabTest, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::create_test_for(&state.db_path, input, &actor)
}

#[tauri::command]
pub fn update_lab_test(
    id: i64,
    input: UpdateLabTest,
    state: State<'_, AppState>,
) -> Result<LabTest, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::update_test_for(&state.db_path, id, input, &actor)
}

/// Prices stay with administrators so lab staff never handle billing amounts.
#[tauri::command]
pub fn set_lab_test_price(
    id: i64,
    input: SetLabTestPrice,
    state: State<'_, AppState>,
) -> Result<LabTest, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    lab_service::set_price(&state.db_path, id, input)
}

/// Deletes a test nothing uses; anything else must be deactivated.
#[tauri::command]
pub fn delete_lab_test(id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    lab_service::delete_test(&state.db_path, id, &actor)
}

/// Category and active changes for lab staff; price actions stay admin-only in the service.
#[tauri::command]
pub fn bulk_update_lab_tests(
    input: BulkLabTestUpdate,
    state: State<'_, AppState>,
) -> Result<BulkLabTestResult, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::bulk_update_tests(&state.db_path, input, &actor)
}

#[tauri::command]
pub fn seed_common_lab_tests(state: State<'_, AppState>) -> Result<LabSeedResult, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    lab_service::seed_common(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_lab_profiles(state: State<'_, AppState>) -> Result<Vec<LabProfile>, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::list_profiles_for(&state.db_path, &actor)
}

#[tauri::command]
pub fn get_lab_profile(id: i64, state: State<'_, AppState>) -> Result<LabProfile, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::get_profile_for(&state.db_path, id, &actor)
}

#[tauri::command]
pub fn create_lab_profile(
    input: CreateLabProfile,
    state: State<'_, AppState>,
) -> Result<LabProfile, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::create_profile_for(&state.db_path, input, &actor)
}

#[tauri::command]
pub fn update_lab_profile(
    id: i64,
    input: UpdateLabProfile,
    state: State<'_, AppState>,
) -> Result<LabProfile, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::update_profile_for(&state.db_path, id, input, &actor)
}

#[tauri::command]
pub fn list_lab_orders(state: State<'_, AppState>) -> Result<Vec<LabOrderSummary>, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::list_orders_for(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_visit_lab_orders(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<LabOrder>, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::list_visit_orders_for(&state.db_path, visit_id, &actor)
}

#[tauri::command]
pub fn list_patient_lab_orders(
    patient_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<LabOrder>, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::list_patient_orders_for(&state.db_path, patient_id, &actor)
}

#[tauri::command]
pub fn get_lab_order(id: i64, state: State<'_, AppState>) -> Result<LabOrder, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::get_order_for(&state.db_path, id, &actor)
}

#[tauri::command]
pub fn get_lab_history_for_report(
    lab_order_id: i64,
    state: State<'_, AppState>,
) -> Result<ReportLabHistory, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_READ_ROLES)?;
    lab_service::get_lab_history_for_report(&state.db_path, lab_order_id, &actor)
}

#[tauri::command]
pub fn create_lab_order(
    input: CreateLabOrder,
    state: State<'_, AppState>,
) -> Result<LabOrder, AppError> {
    let actor = auth::require_any(&state, &auth::PRESCRIBER_ROLES)?;
    lab_service::create_order_for(&state.db_path, &state.events, input, &actor)
}

/// Lab-only intake: registers the patient and hands billing to reception.
#[tauri::command]
pub fn create_lab_intake(
    input: NewLabIntake,
    state: State<'_, AppState>,
) -> Result<LabIntakeResult, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_intake_service::create(&state.db_path, &state.events, &actor, input)
}

#[tauri::command]
pub fn set_lab_order_status(
    id: i64,
    input: SetLabOrderStatus,
    state: State<'_, AppState>,
) -> Result<LabOrder, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::set_order_status_for(&state.db_path, &state.events, id, input, &actor)
}

#[tauri::command]
pub fn record_lab_result(
    id: i64,
    input: RecordLabResult,
    state: State<'_, AppState>,
) -> Result<LabOrderItem, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::record_result_for(&state.db_path, &state.events, id, input, &actor)
}

#[tauri::command]
pub fn refuse_lab_item(
    id: i64,
    input: RefuseLabItem,
    state: State<'_, AppState>,
) -> Result<LabOrderItem, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::refuse_item_for(&state.db_path, &state.events, id, input, &actor)
}

#[tauri::command]
pub fn clear_lab_result_override(
    id: i64,
    state: State<'_, AppState>,
) -> Result<LabOrderItem, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    lab_service::clear_result_override_for(&state.db_path, &state.events, id, &actor)
}
