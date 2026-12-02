use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use axum::Router;
use axum_server::tls_rustls::RustlsConfig;
use tower_http::cors::CorsLayer;

use crate::db::AppState;

use super::{api, spa};

/// Certificate files live beside the database in a `tls/` folder. The helper
/// script generates them together with a CA that staff devices must trust.
fn tls_dir(db_path: &Path) -> PathBuf {
    std::env::var_os("BCH_TLS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            db_path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join("tls")
        })
}

/// HTTPS is used whenever a complete certificate pair is present. Without one
/// the server still starts on plain HTTP so the desktop app is never blocked.
async fn tls_config(db_path: &Path) -> io::Result<Option<RustlsConfig>> {
    let directory = tls_dir(db_path);
    let cert = directory.join("cert.pem");
    let key = directory.join("key.pem");
    if !cert.is_file() || !key.is_file() {
        return Ok(None);
    }
    RustlsConfig::from_pem_file(cert, key).await.map(Some)
}

pub async fn serve(state: AppState, dist: PathBuf, port: u16) -> Result<(), io::Error> {
    // Delivers scheduled notifications onto the SSE broadcast channel.
    tokio::spawn(crate::services::notification_worker::run(
        state.db_path.clone(),
        state.events.clone(),
    ));
    // Enqueues 30-minute shift reminders from today's duty roster.
    tokio::spawn(crate::services::notification_worker::run_shift_reminders(
        state.db_path.clone(),
        state.events.clone(),
    ));
    // Wakes phones whose background listener is frozen.
    tokio::spawn(crate::services::push_service::run(
        state.db_path.clone(),
        state.events.clone(),
    ));
    let app = Router::new()
        .nest(
            "/api",
            api::router(state.clone()).layer(CorsLayer::permissive()),
        )
        .with_state(state.clone())
        .fallback_service(spa::router(dist));
    let address = SocketAddr::from(([0, 0, 0, 0], port));

    match tls_config(&state.db_path).await? {
        Some(tls) => {
            eprintln!("LAN server listening on https://bismi.local:{port} (custom CA required)");
            axum_server::bind_rustls(address, tls)
                .serve(app.into_make_service_with_connect_info::<SocketAddr>())
                .await
        }
        None => {
            eprintln!(
                "LAN server listening on http://0.0.0.0:{port} (no tls/cert.pem + tls/key.pem)"
            );
            let listener = tokio::net::TcpListener::bind(address).await?;
            // Peer addresses feed the LAN-only middleware and attendance IPs.
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
        }
    }
}
