use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::home_visit::HomeVisitDefaults;
use crate::models::settings::{LanInfo, PrintPreferences};
use crate::services::{backup_service, lan_guard, pdf_template_service, settings_service};

#[tauri::command]
pub fn list_settings(state: State<'_, AppState>) -> Result<Vec<(String, String)>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    settings_service::all(&state.db_path)
}

#[tauri::command]
pub fn get_lan_info(state: State<'_, AppState>) -> Result<LanInfo, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    lan_guard::lan_info(&state.db_path)
}

/// Device-local and IPC-only (never dispatched over HTTP): the connect screen
/// shows this device's own LAN address. It reads no hospital data, and it must
/// work on Android where no session state is managed, so it has no role check.
#[tauri::command]
pub fn get_local_ip() -> Option<String> {
    lan_guard::device_ip()
}

#[tauri::command]
pub fn get_pdf_engine(
    kind: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    pdf_template_service::engine_for(&state.db_path, kind.as_deref())
}

#[tauri::command]
pub fn set_pdf_engine(
    kind: String,
    engine: String,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let user = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    pdf_template_service::set_engine(&state.db_path, &kind, &engine, &user.username)
}

#[tauri::command]
pub fn list_pdf_engines(
    state: State<'_, AppState>,
) -> Result<std::collections::BTreeMap<String, String>, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    pdf_template_service::list_engines(&state.db_path)
}

#[tauri::command]
pub fn get_print_preferences(state: State<'_, AppState>) -> Result<PrintPreferences, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    settings_service::print_preferences(&state.db_path)
}

#[tauri::command]
pub fn get_home_visit_defaults(state: State<'_, AppState>) -> Result<HomeVisitDefaults, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    settings_service::home_visit_defaults(&state.db_path)
}

#[tauri::command]
pub fn set_setting(key: String, value: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let user = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    backup_service::set_setting(&state.db_path, &key, &value, Some(&user.username))
}
