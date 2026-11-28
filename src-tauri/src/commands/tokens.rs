use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::services::reports::pdf::token_slip;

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
