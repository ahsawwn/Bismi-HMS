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

use std::path::Path;

use crate::db::{self, repositories::settings_repo, AppState};
use crate::errors::AppError;

const DEFAULT_PORT: u16 = 3777;

pub(crate) fn server_config(db_path: &Path) -> Result<(bool, u16), AppError> {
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
                if let Err(error) = router::serve(state, port).await {
                    eprintln!("HTTP server on port {port} stopped: {error}");
                }
            });
        })
        .map_err(AppError::Io)?;
    Ok(())
}
