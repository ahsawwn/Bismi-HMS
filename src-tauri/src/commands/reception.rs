use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::home_visit::{ScheduleHomeVisit, ScheduleHomeVisitResult};
use crate::models::reception::{NewReceptionVisit, ReceptionVisitResult};
use crate::services::{home_visit_service, reception_service};

#[tauri::command]
pub fn create_reception_visit(
    input: NewReceptionVisit,
    state: State<'_, AppState>,
) -> Result<ReceptionVisitResult, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    reception_service::create(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn schedule_home_visit(
    input: ScheduleHomeVisit,
    state: State<'_, AppState>,
) -> Result<ScheduleHomeVisitResult, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    home_visit_service::schedule(&state.db_path, &state.events, &actor, input)
}
