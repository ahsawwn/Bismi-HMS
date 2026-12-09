use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::services::seed_service::{self, SeedStatus, SeedSummary};

/// Admin only. Refused (`SEED_REFUSED`) once any doctor, ward, staff member
/// or second user exists.
#[tauri::command]
pub fn seed_bismi_defaults(state: State<'_, AppState>) -> Result<SeedSummary, AppError> {
    let user = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    seed_service::seed_bismi_defaults(&state.db_path, &user.username)
}

#[tauri::command]
pub fn is_bismi_seeded(state: State<'_, AppState>) -> Result<bool, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    seed_service::is_already_seeded(&state.db_path)
}

#[tauri::command]
pub fn get_seed_status(state: State<'_, AppState>) -> Result<SeedStatus, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    seed_service::status(&state.db_path)
}
