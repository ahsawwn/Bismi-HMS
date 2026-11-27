use std::path::PathBuf;

use axum::Router;
use tower_http::cors::CorsLayer;

use crate::db::AppState;

use super::{api, spa};

pub async fn serve(state: AppState, dist: PathBuf, port: u16) -> Result<(), std::io::Error> {
    let app = Router::new()
        .nest("/api", api::router(state.clone()).layer(CorsLayer::permissive()))
        .with_state(state)
        .fallback_service(spa::router(dist));
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    axum::serve(listener, app).await
}
