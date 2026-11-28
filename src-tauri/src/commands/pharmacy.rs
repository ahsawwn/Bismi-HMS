use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::pharmacy::{
    CreatePharmacyItem, CreatePharmacyMovement, PharmacyItem, PharmacyMovement,
    UpdatePharmacyItem,
};
use crate::services::pharmacy_service;

#[tauri::command]
pub fn list_pharmacy_items(state: State<'_, AppState>) -> Result<Vec<PharmacyItem>, AppError> {
    auth::require_any(&state, &auth::PHARMACY_ROLES)?;
    pharmacy_service::list_items(&state.db_path, true)
}

#[tauri::command]
pub fn pharmacy_low_stock_count(state: State<'_, AppState>) -> Result<i64, AppError> {
    auth::require_any(&state, &auth::PHARMACY_ROLES)?;
    pharmacy_service::low_stock_count(&state.db_path)
}

#[tauri::command]
pub fn create_pharmacy_item(
    input: CreatePharmacyItem,
    state: State<'_, AppState>,
) -> Result<PharmacyItem, AppError> {
    auth::require_any(&state, &auth::PHARMACY_ROLES)?;
    pharmacy_service::create_item(&state.db_path, input)
}

#[tauri::command]
pub fn update_pharmacy_item(
    id: i64,
    input: UpdatePharmacyItem,
    state: State<'_, AppState>,
) -> Result<PharmacyItem, AppError> {
    auth::require_any(&state, &auth::PHARMACY_ROLES)?;
    pharmacy_service::update_item(&state.db_path, id, input)
}

#[tauri::command]
pub fn record_pharmacy_movement(
    input: CreatePharmacyMovement,
    state: State<'_, AppState>,
) -> Result<PharmacyMovement, AppError> {
    let actor = auth::require_any(&state, &auth::PHARMACY_ROLES)?;
    pharmacy_service::record_movement(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn list_pharmacy_movements(
    item_id: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<PharmacyMovement>, AppError> {
    auth::require_any(&state, &auth::PHARMACY_ROLES)?;
    pharmacy_service::list_movements(&state.db_path, item_id)
}
