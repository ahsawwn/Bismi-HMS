//! Consult text library, drug catalogue picker and patient name autocomplete.

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::services::catalog_service::{drugs, history, names, suggestions, DrugOption, NameSuggestion, Suggestion};

#[tauri::command]
pub fn get_suggestions(
    category: String,
    specialty: Option<String>,
    q: Option<String>,
    limit: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<Suggestion>, AppError> {
    auth::require_any(&state, &auth::CONSULT_LIBRARY_ROLES)?;
    suggestions::list(&state.db_path, &category, specialty, q, limit)
}

#[tauri::command]
pub fn create_suggestion(
    category: String,
    text: String,
    specialty: Option<String>,
    state: State<'_, AppState>,
) -> Result<Suggestion, AppError> {
    let actor = auth::require_any(&state, &auth::CONSULT_ROLES)?;
    suggestions::create(&state.db_path, &category, &text, specialty, actor.id)
}

#[tauri::command]
pub fn record_suggestion_pick(id: i64, state: State<'_, AppState>) -> Result<i64, AppError> {
    auth::require_any(&state, &auth::CONSULT_ROLES)?;
    suggestions::record_pick(&state.db_path, id)
}

#[tauri::command]
pub fn search_drugs(
    q: Option<String>,
    limit: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<DrugOption>, AppError> {
    let actor = auth::require_any(&state, &auth::CONSULT_LIBRARY_ROLES)?;
    drugs::search(&state.db_path, q, Some(actor.id), limit)
}

#[tauri::command]
pub fn list_drug_alternatives(generic_name: String, state: State<'_, AppState>) -> Result<Vec<DrugOption>, AppError> {
    auth::require_any(&state, &auth::CONSULT_LIBRARY_ROLES)?;
    drugs::alternatives(&state.db_path, &generic_name)
}

#[tauri::command]
pub fn record_drug_pick(id: i64, query: Option<String>, state: State<'_, AppState>) -> Result<i64, AppError> {
    let actor = auth::require_any(&state, &auth::CONSULT_ROLES)?;
    drugs::record_pick(&state.db_path, id, Some(actor.id), query)
}

#[tauri::command]
pub fn record_name_pick(id: i64, query: Option<String>, state: State<'_, AppState>) -> Result<(), AppError> {
    let actor = auth::require_authenticated(&state)?;
    history::record(&state.db_path, actor.id, "name", id, &query.unwrap_or_default())
}

#[tauri::command]
pub fn search_name_suggestions(
    q: Option<String>,
    gender: Option<String>,
    limit: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<NameSuggestion>, AppError> {
    let actor = auth::require_authenticated(&state)?;
    names::search(&state.db_path, q, gender, Some(actor.id), limit)
}

#[tauri::command]
pub fn list_available_doctors(
    state: State<'_, AppState>,
) -> Result<Vec<crate::models::doctor::AvailableDoctor>, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    crate::services::doctor_service::list_available_doctors(&state.db_path)
}
