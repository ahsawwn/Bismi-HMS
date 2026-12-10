//! Device-local, IPC-only commands (never dispatched over HTTP), like
//! `get_local_ip`: they change this PC's tray and OS auto-start entry, not
//! hospital data. Settings → General, shown to admins on the desktop host.

use tauri::AppHandle;

use crate::desktop::prefs::{self, DesktopPrefs};

#[tauri::command]
pub fn get_desktop_prefs(app: AppHandle) -> DesktopPrefs {
    prefs::read(&app)
}

#[tauri::command]
pub fn is_autostart_enabled(app: AppHandle) -> Result<bool, String> {
    prefs::autostart_enabled(&app)
}

#[tauri::command]
pub fn enable_autostart(app: AppHandle) -> Result<(), String> {
    prefs::set_autostart(&app, true)
}

#[tauri::command]
pub fn disable_autostart(app: AppHandle) -> Result<(), String> {
    prefs::set_autostart(&app, false)
}

/// "Not now" on the first-run question: remember it was asked.
#[tauri::command]
pub fn dismiss_autostart_prompt(app: AppHandle) -> Result<(), String> {
    prefs::mark_autostart_configured(&app)
}

#[tauri::command]
pub fn set_minimize_to_tray(app: AppHandle, enabled: bool) -> Result<(), String> {
    prefs::set_minimize_to_tray(&app, enabled)
}
