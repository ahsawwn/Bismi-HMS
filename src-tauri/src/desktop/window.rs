//! Main-window helpers shared by the tray, the close handler and a second
//! launch (single-instance).

use tauri::{AppHandle, Manager, Runtime, WebviewWindow, WindowEvent};

use super::prefs;

pub const MAIN: &str = "main";

pub fn show_main<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn toggle_main<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN) {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            show_main(app);
        }
    }
}

/// X, Alt+F4 and the system menu all arrive as `CloseRequested`. The setting is
/// read on every close, so a change applies without a restart. With it off the
/// close goes through and the app (and its LAN server) exits.
pub fn install_close_handler<R: Runtime>(window: &WebviewWindow<R>) {
    let app = window.app_handle().clone();
    let target = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            if prefs::minimize_to_tray(&app) {
                api.prevent_close();
                let _ = target.hide();
            }
        }
    });
}
