use axum::body::Body;
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use include_dir::{include_dir, Dir};

/// The built SPA, embedded at compile time (staged by `build.rs` from `dist/`,
/// minus the APK/installer folders). Installed copies have no `dist/` on disk.
static FRONTEND: Dir<'_> = include_dir!("$OUT_DIR/spa");

/// Hashed Vite output never changes under one name; everything else may.
fn cache_control(path: &str) -> &'static str {
    match path {
        "index.html" | "sw.js" | "manifest.webmanifest" => "no-cache",
        _ if path.starts_with("assets/") => "public, max-age=31536000, immutable",
        _ => "public, max-age=3600",
    }
}

fn file_response(path: &str, contents: &'static [u8]) -> Response {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    (
        [
            (header::CONTENT_TYPE, mime.as_ref().to_owned()),
            (header::CACHE_CONTROL, cache_control(path).to_owned()),
        ],
        Body::from(contents),
    )
        .into_response()
}

/// Public (no auth): the login screen must load. `/api/*` never reaches here —
/// the API router has its own not-found fallback.
pub async fn serve(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    if let Some(file) = FRONTEND.get_file(path) {
        return file_response(path, file.contents());
    }
    // A missing file (e.g. an old hashed chunk) is a real 404: answering it
    // with HTML would surface as a MIME error instead of a reload.
    let last = path.rsplit('/').next().unwrap_or_default();
    if last.contains('.') {
        return StatusCode::NOT_FOUND.into_response();
    }
    match FRONTEND.get_file("index.html") {
        // History fallback: the React router handles /login, /patients/42, …
        Some(index) => file_response("index.html", index.contents()),
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            "Web app not built into this binary (run pnpm build, then rebuild).",
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn get(path: &str) -> Response {
        serve(path.parse().unwrap()).await
    }

    fn header_of(response: &Response, name: header::HeaderName) -> String {
        response.headers()[name].to_str().unwrap().to_owned()
    }

    #[tokio::test]
    async fn serves_index_and_history_fallback() {
        if FRONTEND.get_file("index.html").is_none() {
            return; // no `pnpm build` before this compile
        }
        for path in ["/", "/login", "/patients/42"] {
            let response = get(path).await;
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            assert!(header_of(&response, header::CONTENT_TYPE).starts_with("text/html"));
            assert_eq!(header_of(&response, header::CACHE_CONTROL), "no-cache");
        }
    }

    #[tokio::test]
    async fn assets_are_typed_and_missing_files_are_404() {
        assert_eq!(
            get("/assets/gone-abc123.js").await.status(),
            StatusCode::NOT_FOUND
        );
        let Some(asset) = FRONTEND.get_dir("assets").and_then(|dir| {
            dir.files()
                .find(|f| f.path().extension().is_some_and(|e| e == "js"))
        }) else {
            return;
        };
        let response = get(&format!("/{}", asset.path().display()).replace('\\', "/")).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert!(header_of(&response, header::CONTENT_TYPE).contains("javascript"));
        assert!(header_of(&response, header::CACHE_CONTROL).contains("immutable"));
    }

    #[test]
    fn release_folders_are_not_embedded() {
        assert!(FRONTEND.get_dir("android").is_none());
        assert!(FRONTEND.get_dir("desktop").is_none());
    }
}
