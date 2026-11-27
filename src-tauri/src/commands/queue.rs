use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::queue::{
    IssueToken, QueueDisplay, QueueQuery, SetTokenStatus, TokenStatus, VisitToken,
};
use crate::services::queue_service;

#[tauri::command]
pub fn issue_token(
    input: IssueToken,
    state: State<'_, AppState>,
) -> Result<VisitToken, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    queue_service::issue(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn list_queue(
    business_date: String,
    doctor_id: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<VisitToken>, AppError> {
    let actor = auth::require_any(&state, &auth::QUEUE_ROLES)?;
    queue_service::list_for(
        &state.db_path,
        &actor,
        QueueQuery {
            business_date,
            doctor_id,
        },
    )
}

#[tauri::command]
pub fn call_next_token(
    doctor_id: i64,
    business_date: String,
    state: State<'_, AppState>,
) -> Result<Option<VisitToken>, AppError> {
    let actor = auth::require_any(&state, &auth::CONSULT_ROLES)?;
    queue_service::call_next(&state.db_path, &actor, doctor_id, &business_date)
}

#[tauri::command]
pub fn set_token_status(
    id: i64,
    status: TokenStatus,
    state: State<'_, AppState>,
) -> Result<VisitToken, AppError> {
    let actor = auth::require_any(&state, &auth::QUEUE_ROLES)?;
    queue_service::set_status(&state.db_path, &actor, SetTokenStatus { id, status })
}

/// Public read for the waiting-room window. It deliberately has no auth check
/// and exposes no patient contact details, charges, or revenues.
#[tauri::command]
pub fn get_queue_display(
    business_date: String,
    doctor_id: Option<i64>,
    state: State<'_, AppState>,
) -> Result<QueueDisplay, AppError> {
    queue_service::display(
        &state.db_path,
        QueueQuery {
            business_date,
            doctor_id,
        },
    )
}
