use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::reception::{NewReceptionVisit, ReceptionVisitResult};
use crate::services::reception_service;

#[tauri::command]
pub fn create_reception_visit(
    input: NewReceptionVisit,
    state: State<'_, AppState>,
) -> Result<ReceptionVisitResult, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    reception_service::create(&state.db_path, &actor, input)
}
