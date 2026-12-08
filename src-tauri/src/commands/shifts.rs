use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::shift::{
    ActiveShiftRow, CashierShift, CloseOrphanedShift, CloseShift, CreateShiftDefinition, ForceShiftAction, OpenShift,
    PauseShift, ResumeShift, Shift, ShiftContext, ShiftDefinition, ShiftHistoryRow,
    ShiftRangeQuery, ShiftState, ShiftWorkQuery, ShiftWorkRow, UpdateShiftDefinition,
};
use crate::services::{session_service, shift_definition_service, shift_service};

/// Money-free shift status needed by every role to open the app shell.
#[tauri::command]
pub fn get_current_shift(state: State<'_, AppState>) -> Result<Option<ShiftContext>, AppError> {
    let actor = auth::require_any(&state, &auth::ALL_ROLES)?;
    shift_service::context_for(&state.db_path, &actor)
}

#[tauri::command]
pub fn get_active_shift(state: State<'_, AppState>) -> Result<Option<Shift>, AppError> {
    let actor = auth::require_any(&state, &auth::FINANCE_ROLES)?;
    shift_service::active_for(&state.db_path, &actor)
}

#[tauri::command]
pub fn open_shift(input: OpenShift, state: State<'_, AppState>) -> Result<Shift, AppError> {
    let actor = auth::require_any(&state, &auth::SHIFT_ROLES)?;
    let mut input = input;
    input.opened_by = Some(actor.username);
    shift_service::open_for_signed_in(&state.db_path, input)
}

#[tauri::command]
pub fn close_shift(input: CloseShift, state: State<'_, AppState>) -> Result<Shift, AppError> {
    let actor = auth::require_any(&state, &auth::SHIFT_ROLES)?;
    let ip = session_service::client_ip(&state)?;
    shift_service::close_notifying(&state.db_path, Some(&state.events), input, &actor, ip)
}

/// No OTP: the owner pauses their own shift, an admin anyone's.
#[tauri::command]
pub fn pause_shift(input: PauseShift, state: State<'_, AppState>) -> Result<Shift, AppError> {
    let actor = auth::require_any(&state, &auth::SHIFT_ROLES)?;
    shift_service::pause_shift(&state.db_path, input, &actor)
}

#[tauri::command]
pub fn resume_shift(input: ResumeShift, state: State<'_, AppState>) -> Result<Shift, AppError> {
    let actor = auth::require_any(&state, &auth::SHIFT_ROLES)?;
    shift_service::resume_shift(&state.db_path, input, &actor)
}

#[tauri::command]
pub fn get_shift_state(shift_id: i64, state: State<'_, AppState>) -> Result<ShiftState, AppError> {
    let actor = auth::require_any(&state, &auth::ALL_ROLES)?;
    shift_service::get_shift_state(&state.db_path, shift_id, &actor)
}

/// Admins see everyone's shifts; everyone else only their own.
#[tauri::command]
pub fn list_shift_work(
    input: ShiftWorkQuery,
    state: State<'_, AppState>,
) -> Result<Vec<ShiftWorkRow>, AppError> {
    let actor = auth::require_any(&state, &auth::ALL_ROLES)?;
    shift_service::list_work(&state.db_path, input, &actor)
}

#[tauri::command]
pub fn list_shifts(state: State<'_, AppState>) -> Result<Vec<Shift>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    shift_service::list(&state.db_path)
}

/// Labels only; every role may read these so the shift gate can render.
#[tauri::command]
pub fn list_shift_definitions(
    state: State<'_, AppState>,
) -> Result<Vec<ShiftDefinition>, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    shift_definition_service::list(&state.db_path)
}

#[tauri::command]
pub fn create_shift_definition(
    input: CreateShiftDefinition,
    state: State<'_, AppState>,
) -> Result<ShiftDefinition, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    shift_definition_service::create(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn update_shift_definition(
    id: i64,
    input: UpdateShiftDefinition,
    state: State<'_, AppState>,
) -> Result<ShiftDefinition, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    shift_definition_service::update(&state.db_path, id, input, &actor.username)
}

/// Admin-only removal of a mistaken open shift.
#[tauri::command]
pub fn delete_shift(id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    shift_service::delete(&state.db_path, id, &actor.username)
}

/// Admin-only removal of an unused shift type.
#[tauri::command]
pub fn delete_shift_definition(id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    shift_definition_service::delete(&state.db_path, id, &actor.username)
}

/// Whose drawer the caller's money goes to (own shift, or the cashier's for an admin).
#[tauri::command]
pub fn get_cashier_shift(state: State<'_, AppState>) -> Result<Option<CashierShift>, AppError> {
    let actor = auth::require_any(&state, &auth::SHIFT_ROLES)?;
    shift_service::cashier_for(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_active_shifts(state: State<'_, AppState>) -> Result<Vec<ActiveShiftRow>, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    shift_service::list_active_shifts(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_shifts_range(
    input: ShiftRangeQuery,
    state: State<'_, AppState>,
) -> Result<Vec<ShiftHistoryRow>, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    shift_service::list_shifts_range(&state.db_path, input, &actor)
}

#[tauri::command]
pub fn force_pause_shift(input: ForceShiftAction, state: State<'_, AppState>) -> Result<Shift, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    shift_service::force_pause_shift(&state.db_path, input, &actor)
}

#[tauri::command]
pub fn force_resume_shift(input: ForceShiftAction, state: State<'_, AppState>) -> Result<Shift, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    shift_service::force_resume_shift(&state.db_path, input, &actor)
}

#[tauri::command]
pub fn force_close_shift(input: ForceShiftAction, state: State<'_, AppState>) -> Result<Shift, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    shift_service::force_close_shift(&state.db_path, input, &actor)
}

/// Recovery dialog: a new session in the caller's paused or orphaned shift.
#[tauri::command]
pub fn resume_orphaned_shift(shift_id: i64, state: State<'_, AppState>) -> Result<Shift, AppError> {
    let actor = auth::require_any(&state, &auth::SHIFT_ROLES)?;
    shift_service::resume_orphaned_shift(&state.db_path, &state.events, shift_id, &actor)
}

/// Recovery dialog: close with a cash count (owner + OTP, or admin), or an
/// admin closing without one.
#[tauri::command]
pub fn close_orphaned_shift(input: CloseOrphanedShift, state: State<'_, AppState>) -> Result<Shift, AppError> {
    let actor = auth::require_any(&state, &auth::SHIFT_ROLES)?;
    let ip = session_service::client_ip(&state)?;
    shift_service::close_orphaned_shift(&state.db_path, &state.events, input, &actor, ip)
}
