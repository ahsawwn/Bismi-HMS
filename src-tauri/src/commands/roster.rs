use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::roster::{
    BulkRosterInput, BulkRosterResult, RosterEntry, SaveRosterEntry, StaffRoster,
};
use crate::services::roster_service;

#[tauri::command]
pub fn list_roster(
    from: String,
    to: String,
    state: State<'_, AppState>,
) -> Result<Vec<StaffRoster>, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    roster_service::list_range(&state.db_path, &from, &to)
}

#[tauri::command]
pub fn get_week_roster(
    from: String,
    state: State<'_, AppState>,
) -> Result<Vec<StaffRoster>, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    roster_service::get_week_roster(&state.db_path, &from)
}

#[tauri::command]
pub fn save_roster_entry(
    input: SaveRosterEntry,
    state: State<'_, AppState>,
) -> Result<RosterEntry, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    roster_service::save(&state.db_path, &state.events, &actor, input)
}

#[tauri::command]
pub fn bulk_assign_roster(
    input: BulkRosterInput,
    state: State<'_, AppState>,
) -> Result<BulkRosterResult, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    roster_service::bulk_assign(&state.db_path, &state.events, &actor, input)
}

#[tauri::command]
pub fn delete_roster_entry(id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    roster_service::delete(&state.db_path, &state.events, &actor, id)
}

#[tauri::command]
pub fn get_my_roster(
    from: String,
    to: String,
    state: State<'_, AppState>,
) -> Result<Vec<RosterEntry>, AppError> {
    let user = auth::require_authenticated(&state)?;
    roster_service::get_my_roster(&state.db_path, &user, &from, &to)
}

#[tauri::command]
pub fn get_today_roster(state: State<'_, AppState>) -> Result<Option<RosterEntry>, AppError> {
    let user = auth::require_authenticated(&state)?;
    roster_service::get_today_for_user(&state.db_path, &user)
}
