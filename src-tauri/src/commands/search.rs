use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::search::SearchResult;
use crate::services::search_service;

#[tauri::command]
pub fn global_search(
    query: String,
    state: State<'_, AppState>,
) -> Result<Vec<SearchResult>, AppError> {
    let actor = auth::require_any(&state, &auth::FINANCE_ROLES)?;
    search_service::search_for(&state.db_path, &query, &actor)
}
