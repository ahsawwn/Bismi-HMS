//! Desktop host shell: system tray, minimize-to-tray on close, auto-start on
//! login and the `--minimized` launch flag. The embedded Axum server lives as
//! long as the process, so hiding the window keeps the LAN server up.

pub mod prefs;
pub mod tray;
pub mod window;

/// Argument the OS auto-start entry launches us with: start hidden in the tray.
pub const MINIMIZED_ARG: &str = "--minimized";

pub fn started_minimized() -> bool {
    std::env::args().any(|arg| arg == MINIMIZED_ARG)
}
