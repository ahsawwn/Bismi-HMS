//! In-app updates, sourced from GitHub Releases via the Tauri updater
//! plugin. IPC-only (never dispatched over HTTP) — see `services::update_service`.

use tauri::{AppHandle, State};

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::services::update_service::{self, UpdateInfo};

/// Any signed-in user may see whether an update exists (the banner is
/// visible to everyone); only an admin can apply one (see `apply_update`).
#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<UpdateInfo, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    update_service::check_for_update(&app).await
}

#[tauri::command]
pub async fn apply_update(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    update_service::apply_update(&app).await
}

/// Called once on startup: if a prior install just applied a new version,
/// return it so the shell can show a one-time "Updated to v{version}" toast.
#[tauri::command]
pub fn take_applied_update_version(app: AppHandle) -> Option<String> {
    update_service::take_applied_version(&app)
}
