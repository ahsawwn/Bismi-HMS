//! The tray icon is always present on desktop: with the window hidden it is the
//! only way back in, so it is never removed.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, Emitter, Runtime};

use super::window::{show_main, toggle_main};

/// Frontend listens for this and opens Settings → About.
pub const CHECK_UPDATES_EVENT: &str = "tray:check_updates";

pub fn build<R: Runtime>(app: &App<R>, server_running: bool) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Open Bismi", true, None::<&str>)?;
    let status_text = if server_running { "Server: Running" } else { "Server: Off (Settings → Server & LAN)" };
    let status = MenuItem::with_id(app, "server_status", status_text, false, None::<&str>)?;
    let updates = MenuItem::with_id(app, "check_updates", "Check for Updates", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Bismi", true, None::<&str>)?;
    let sep_top = PredefinedMenuItem::separator(app)?;
    let sep_bottom = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&show, &sep_top, &status, &updates, &sep_bottom, &quit])?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("Bismi Complex Hospital HMS")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main(app),
            "check_updates" => {
                show_main(app);
                let _ = app.emit(CHECK_UPDATES_EVENT, ());
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => toggle_main(tray.app_handle()),
            // Windows sends two clicks first (show, hide); end on shown.
            TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => {
                show_main(tray.app_handle())
            }
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}
