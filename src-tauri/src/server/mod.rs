mod api;
mod auth;
mod dispatch;
mod document_routes;
mod error;
mod notification_routes;
mod payment_routes;
mod roster_routes;
mod router;
mod spa;
mod sse;

use std::path::{Path, PathBuf};

use crate::db::{self, repositories::settings_repo, AppState};
use crate::errors::AppError;

const DEFAULT_PORT: u16 = 3777;

/// The built single-page app is the same asset tree for the Tauri webview and
/// the embedded HTTP server. Bundles include `dist/`; development builds find
/// it next to `src-tauri`.
pub fn web_dist() -> PathBuf {
    let candidates = [
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_path_buf))
            .map(|dir| dir.join("dist")),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dist")),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|path| path.join("index.html").is_file())
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dist"))
}

fn server_config(db_path: &Path) -> Result<(bool, u16), AppError> {
    let connection = db::open(db_path)?;
    let enabled = settings_repo::get(&connection, "server.enabled")?
        .unwrap_or_else(|| "true".into())
        .eq_ignore_ascii_case("true");
    let port = settings_repo::get(&connection, "server.port")?
        .and_then(|value| value.trim().parse::<u16>().ok())
        .filter(|port| *port != 0)
        .unwrap_or(DEFAULT_PORT);
    Ok((enabled, port))
}

/// Starts the LAN server on a background runtime. A busy port is logged but
/// never prevents the Tauri desktop front door from opening.
pub fn spawn(state: AppState) -> Result<(), AppError> {
    let (enabled, port) = server_config(&state.db_path)?;
    if !enabled {
        return Ok(());
    }
    let dist = web_dist();
    std::thread::Builder::new()
        .name("bismi-http".into())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(error) => {
                    eprintln!("HTTP server runtime failed: {error}");
                    return;
                }
            };
            runtime.block_on(async move {
                if let Err(error) = router::serve(state, dist, port).await {
                    eprintln!("HTTP server on port {port} stopped: {error}");
                }
            });
        })
        .map_err(AppError::Io)?;
    Ok(())
}
