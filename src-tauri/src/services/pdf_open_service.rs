//! Saves already-rendered PDF bytes on this device and opens them in the
//! platform viewer. Device-local like `get_local_ip`: the bytes came from the
//! server over the authenticated HTTP API, so there is no AppState or role
//! check here (Android has no AppState at all).

use tauri::{AppHandle, Runtime};

use crate::errors::AppError;

#[cfg(target_os = "android")]
pub async fn save_and_open<R: Runtime>(
    app: &AppHandle<R>,
    bytes: &[u8],
    filename: &str,
) -> Result<String, AppError> {
    use tauri::Manager;

    use crate::pdf_viewer::PdfViewer;
    use crate::services::pdf_save_service;

    #[derive(serde::Serialize)]
    struct OpenArgs {
        path: String,
    }
    #[derive(serde::Deserialize)]
    struct OpenResponse {
        uri: String,
    }

    if bytes.is_empty() {
        return Err(AppError::Validation("PDF bytes are empty".into()));
    }
    // cacheDir/pdf is covered by `<cache-path>` in res/xml/file_paths.xml.
    let directory = app.path().app_cache_dir().map_err(io_other)?.join("pdf");
    std::fs::create_dir_all(&directory)?;
    let path = directory.join(pdf_save_service::safe_file_name(filename));
    std::fs::write(&path, bytes)?;

    let viewer = app.state::<PdfViewer<R>>();
    let response: OpenResponse = viewer
        .0
        .run_mobile_plugin_async(
            "open",
            OpenArgs {
                path: path.to_string_lossy().into_owned(),
            },
        )
        .await
        .map_err(io_other)?;
    Ok(response.uri)
}

#[cfg(not(target_os = "android"))]
pub async fn save_and_open<R: Runtime>(
    app: &AppHandle<R>,
    bytes: &[u8],
    filename: &str,
) -> Result<String, AppError> {
    use tauri_plugin_opener::OpenerExt;

    let path = crate::services::pdf_save_service::save(bytes, filename)?;
    app.opener()
        .open_path(&path, None::<&str>)
        .map_err(io_other)?;
    Ok(path)
}

fn io_other(error: impl std::fmt::Display) -> AppError {
    AppError::Io(std::io::Error::other(format!("Could not open the PDF: {error}")))
}
