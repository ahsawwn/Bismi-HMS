use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::night_pharmacy::{
    CycleDetail, CycleOutcome, DiscardNightStock, DiscrepancyLine, DispenseNight, DispenseResult,
    NightBatch, NightCandidate, NightCycle, NightItem, NightStatus, NightStock, SaveNightItem,
};
use crate::models::report::DateRange;
use crate::services::night_pharmacy_service::{self as night, Actor};

fn actor(user: &crate::models::user::SessionUser) -> Actor<'_> {
    Actor {
        id: Some(user.id),
        name: &user.username,
    }
}

#[tauri::command]
pub fn night_pharmacy_status(state: State<'_, AppState>) -> Result<NightStatus, AppError> {
    auth::require_any(&state, &auth::NIGHT_PHARMACY_ROLES)?;
    night::status(&state.db_path)
}

#[tauri::command]
pub fn list_night_stock(state: State<'_, AppState>) -> Result<NightStock, AppError> {
    auth::require_any(&state, &auth::NIGHT_PHARMACY_ROLES)?;
    night::stock(&state.db_path)
}

#[tauri::command]
pub fn list_night_items(state: State<'_, AppState>) -> Result<Vec<NightItem>, AppError> {
    auth::require_any(&state, &auth::NIGHT_PHARMACY_ROLES)?;
    night::list_items(&state.db_path)
}

#[tauri::command]
pub fn list_night_candidates(state: State<'_, AppState>) -> Result<Vec<NightCandidate>, AppError> {
    auth::require_any(&state, &auth::PHARMACY_ROLES)?;
    night::list_candidates(&state.db_path)
}

#[tauri::command]
pub fn create_night_item(
    input: SaveNightItem,
    state: State<'_, AppState>,
) -> Result<NightItem, AppError> {
    let user = auth::require_any(&state, &auth::PHARMACY_ROLES)?;
    night::create_item(&state.db_path, input, &user.username)
}

#[tauri::command]
pub fn update_night_item(
    id: i64,
    input: SaveNightItem,
    state: State<'_, AppState>,
) -> Result<NightItem, AppError> {
    let user = auth::require_any(&state, &auth::PHARMACY_ROLES)?;
    night::update_item(&state.db_path, id, input, &user.username)
}

#[tauri::command]
pub fn import_night_items(
    pharmacy_item_ids: Vec<i64>,
    state: State<'_, AppState>,
) -> Result<i64, AppError> {
    let user = auth::require_any(&state, &auth::PHARMACY_ROLES)?;
    night::import_items(&state.db_path, pharmacy_item_ids, &user.username)
}

#[tauri::command]
pub fn open_night_cycle(
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<CycleOutcome, AppError> {
    let user = auth::require_any(&state, &auth::NIGHT_PHARMACY_ROLES)?;
    night::open_cycle(&state.db_path, actor(&user), false, notes)
}

#[tauri::command]
pub fn close_night_cycle(
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<CycleOutcome, AppError> {
    let user = auth::require_any(&state, &auth::NIGHT_PHARMACY_ROLES)?;
    night::close_cycle(&state.db_path, actor(&user), false, notes)
}

#[tauri::command]
pub fn force_open_night_cycle(
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<CycleOutcome, AppError> {
    let user = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    night::open_cycle(&state.db_path, actor(&user), true, notes)
}

#[tauri::command]
pub fn force_close_night_cycle(
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<CycleOutcome, AppError> {
    let user = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    night::close_cycle(&state.db_path, actor(&user), true, notes)
}

#[tauri::command]
pub fn dispense_night(
    input: DispenseNight,
    state: State<'_, AppState>,
) -> Result<DispenseResult, AppError> {
    let user = auth::require_any(&state, &auth::NIGHT_PHARMACY_ROLES)?;
    night::dispense(&state.db_path, input, actor(&user))
}

#[tauri::command]
pub fn discard_night_stock(
    input: DiscardNightStock,
    state: State<'_, AppState>,
) -> Result<NightBatch, AppError> {
    let user = auth::require_any(&state, &auth::NIGHT_PHARMACY_ROLES)?;
    night::discard_expired(&state.db_path, input, actor(&user))
}

#[tauri::command]
pub fn list_night_cycles(
    from: String,
    to: String,
    state: State<'_, AppState>,
) -> Result<Vec<NightCycle>, AppError> {
    auth::require_any(&state, &auth::NIGHT_PHARMACY_ROLES)?;
    night::list_cycles(&state.db_path, &from, &to)
}

#[tauri::command]
pub fn get_night_cycle(id: i64, state: State<'_, AppState>) -> Result<CycleDetail, AppError> {
    auth::require_any(&state, &auth::NIGHT_PHARMACY_ROLES)?;
    night::cycle_detail(&state.db_path, id)
}

#[tauri::command]
pub fn night_pharmacy_discrepancies(
    from: String,
    to: String,
    state: State<'_, AppState>,
) -> Result<Vec<DiscrepancyLine>, AppError> {
    auth::require_any(&state, &auth::NIGHT_PHARMACY_ROLES)?;
    night::discrepancies(&state.db_path, &from, &to)
}

#[tauri::command]
pub fn generate_night_pharmacy_report(
    input: DateRange,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    night::night_pharmacy_report(&state.db_path, input)
        .map(|path| path.to_string_lossy().into_owned())
}
