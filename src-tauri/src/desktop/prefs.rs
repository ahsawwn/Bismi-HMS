//! Preferences that belong to this machine, not the hospital database: a
//! desktop pointed at another server keeps its own. Stored with the store
//! plugin in `desktop-prefs.json` in the app's data folder.

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Runtime};
use tauri_plugin_store::StoreExt;

const FILE: &str = "desktop-prefs.json";
const MINIMIZE_TO_TRAY: &str = "minimizeToTray";
const AUTOSTART_CONFIGURED: &str = "autostartConfigured";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopPrefs {
    pub minimize_to_tray: bool,
    pub autostart_enabled: bool,
    /// False until an admin answered the first-run auto-start question.
    pub autostart_configured: bool,
}

fn read_bool<R: Runtime>(app: &AppHandle<R>, key: &str, default: bool) -> bool {
    app.store(FILE)
        .ok()
        .and_then(|store| store.get(key))
        .and_then(|value| value.as_bool())
        .unwrap_or(default)
}

fn write_bool<R: Runtime>(app: &AppHandle<R>, key: &str, value: bool) -> Result<(), String> {
    let store = app.store(FILE).map_err(|e| e.to_string())?;
    store.set(key, Value::Bool(value));
    store.save().map_err(|e| e.to_string())
}

/// Default on: closing the window must not stop the LAN server.
pub fn minimize_to_tray<R: Runtime>(app: &AppHandle<R>) -> bool {
    read_bool(app, MINIMIZE_TO_TRAY, true)
}

pub fn set_minimize_to_tray<R: Runtime>(app: &AppHandle<R>, value: bool) -> Result<(), String> {
    write_bool(app, MINIMIZE_TO_TRAY, value)
}

pub fn autostart_configured<R: Runtime>(app: &AppHandle<R>) -> bool {
    read_bool(app, AUTOSTART_CONFIGURED, false)
}

pub fn mark_autostart_configured<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    write_bool(app, AUTOSTART_CONFIGURED, true)
}

#[cfg(desktop)]
pub fn autostart_enabled<R: Runtime>(app: &AppHandle<R>) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[cfg(desktop)]
pub fn set_autostart<R: Runtime>(app: &AppHandle<R>, enabled: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let launcher = app.autolaunch();
    let result = if enabled { launcher.enable() } else { launcher.disable() };
    result.map_err(|e| e.to_string())?;
    mark_autostart_configured(app)
}

#[cfg(not(desktop))]
pub fn autostart_enabled<R: Runtime>(_app: &AppHandle<R>) -> Result<bool, String> {
    Ok(false)
}

#[cfg(not(desktop))]
pub fn set_autostart<R: Runtime>(_app: &AppHandle<R>, _enabled: bool) -> Result<(), String> {
    Err("Auto-start is only available on the desktop app".into())
}

pub fn read<R: Runtime>(app: &AppHandle<R>) -> DesktopPrefs {
    DesktopPrefs {
        minimize_to_tray: minimize_to_tray(app),
        autostart_enabled: autostart_enabled(app).unwrap_or(false),
        autostart_configured: autostart_configured(app),
    }
}
