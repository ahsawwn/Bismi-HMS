use std::path::PathBuf;

use axum::Router;
use tower_http::services::{ServeDir, ServeFile};

/// Static assets are served from `dist/`; unknown non-API paths fall back to
/// `index.html` so the React router can handle `/login`, `/queue-display`, etc.
pub fn router(dist: PathBuf) -> Router {
    let index = dist.join("index.html");
    Router::new().fallback_service(ServeDir::new(dist).fallback(ServeFile::new(index)))
}
