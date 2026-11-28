use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::queue::{CancelTokenInput, QueueGroup, VisitToken};
use crate::services::reports::pdf::token_slip;
use crate::services::queue_service;

#[tauri::command]
pub fn recall_token(id: i64, state: State<'_, AppState>) -> Result<VisitToken, AppError> {
    let actor = auth::require_any(&state, &auth::CONSULT_ROLES)?;
    queue_service::recall(&state.db_path, &actor, id)
}

#[tauri::command]
pub fn mark_token_done(id: i64, state: State<'_, AppState>) -> Result<VisitToken, AppError> {
    let actor = auth::require_any(&state, &auth::CONSULT_ROLES)?;
    queue_service::mark_done(&state.db_path, &actor, id)
}

#[tauri::command]
pub fn skip_token(id: i64, state: State<'_, AppState>) -> Result<VisitToken, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    queue_service::skip(&state.db_path, &actor, id)
}

#[tauri::command]
pub fn unskip_token(id: i64, state: State<'_, AppState>) -> Result<VisitToken, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    queue_service::unskip(&state.db_path, &actor, id)
}

#[tauri::command]
pub fn cancel_token(
    input: CancelTokenInput,
    state: State<'_, AppState>,
) -> Result<VisitToken, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    queue_service::cancel(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn get_queue_for_date(
    business_date: String,
    state: State<'_, AppState>,
) -> Result<Vec<QueueGroup>, AppError> {
    let actor = auth::require_any(&state, &auth::QUEUE_ROLES)?;
    queue_service::grouped(&state.db_path, &actor, &business_date)
}

#[tauri::command]
pub fn generate_token_slip(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    Ok(token_slip::generate(&state.db_path, visit_id)?
        .to_string_lossy()
        .into_owned())
}

#[tauri::command]
pub fn mark_thermal_printed(
    visit_id: i64,
    kind: String,
    state: State<'_, AppState>,
) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    token_slip::mark_printed(&state.db_path, visit_id, &kind, &actor)?;
    Ok(true)
}
