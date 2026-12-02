use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::trolley::{
    ConsumeResult, ConsumeTrolley, DisposeTrolleyStock, RestockTrolley, SaveTrolleyItem,
    TrolleyActivity, TrolleyBatch, TrolleyItem, TrolleyItemDetail, TrolleySource, TrolleyStatus,
    TrolleyVisitOption,
};
use crate::services::trolley_service::{self, Actor};

#[tauri::command]
pub fn list_trolley_items(state: State<'_, AppState>) -> Result<Vec<TrolleyItem>, AppError> {
    auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::list_items(&state.db_path, true)
}

#[tauri::command]
pub fn get_trolley_item(
    id: i64,
    state: State<'_, AppState>,
) -> Result<TrolleyItemDetail, AppError> {
    auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::get_item_with_batches(&state.db_path, id)
}

#[tauri::command]
pub fn create_trolley_item(
    input: SaveTrolleyItem,
    state: State<'_, AppState>,
) -> Result<TrolleyItem, AppError> {
    let actor = auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::create_item(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn update_trolley_item(
    id: i64,
    input: SaveTrolleyItem,
    state: State<'_, AppState>,
) -> Result<TrolleyItem, AppError> {
    let actor = auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::update_item(&state.db_path, id, input, &actor.username)
}

#[tauri::command]
pub fn deactivate_trolley_item(
    id: i64,
    state: State<'_, AppState>,
) -> Result<TrolleyItem, AppError> {
    let actor = auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::deactivate_item(&state.db_path, id, &actor.username)
}

#[tauri::command]
pub fn restock_trolley(
    input: RestockTrolley,
    state: State<'_, AppState>,
) -> Result<TrolleyItem, AppError> {
    let actor = auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::restock(
        &state.db_path,
        input,
        Actor {
            id: Some(actor.id),
            name: &actor.username,
        },
    )
}

#[tauri::command]
pub fn consume_from_trolley(
    input: ConsumeTrolley,
    state: State<'_, AppState>,
) -> Result<ConsumeResult, AppError> {
    let actor = auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::consume(
        &state.db_path,
        input,
        Actor {
            id: Some(actor.id),
            name: &actor.username,
        },
    )
}

#[tauri::command]
pub fn dispose_trolley_stock(
    input: DisposeTrolleyStock,
    state: State<'_, AppState>,
) -> Result<TrolleyItem, AppError> {
    let actor = auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::dispose_expired(
        &state.db_path,
        input,
        Actor {
            id: Some(actor.id),
            name: &actor.username,
        },
    )
}

#[tauri::command]
pub fn trolley_low_stock(state: State<'_, AppState>) -> Result<Vec<TrolleyItem>, AppError> {
    auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::low_stock(&state.db_path)
}

#[tauri::command]
pub fn trolley_expiring_soon(state: State<'_, AppState>) -> Result<Vec<TrolleyBatch>, AppError> {
    auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::expiring_soon(&state.db_path)
}

#[tauri::command]
pub fn trolley_status(state: State<'_, AppState>) -> Result<TrolleyStatus, AppError> {
    auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::status(&state.db_path)
}

#[tauri::command]
pub fn trolley_activity(
    date_from: Option<String>,
    date_to: Option<String>,
    limit: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<TrolleyActivity>, AppError> {
    auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::activity(&state.db_path, date_from, date_to, limit)
}

#[tauri::command]
pub fn list_trolley_sources(state: State<'_, AppState>) -> Result<Vec<TrolleySource>, AppError> {
    auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::list_sources(&state.db_path)
}

#[tauri::command]
pub fn list_trolley_visit_options(
    state: State<'_, AppState>,
) -> Result<Vec<TrolleyVisitOption>, AppError> {
    auth::require_any(&state, &auth::TROLLEY_ROLES)?;
    trolley_service::list_visit_options(&state.db_path)
}

#[tauri::command]
pub fn seed_trolley_items(state: State<'_, AppState>) -> Result<i64, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    trolley_service::seed_common_items(&state.db_path, &actor.username)
}
