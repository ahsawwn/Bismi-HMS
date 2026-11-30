//! Turns this device's background notification listener on or off. Device-local
//! like `save_pdf_and_open`: the listener authenticates to the server itself,
//! so there is no AppState or role check (Android has no AppState at all).

use tauri::{AppHandle, Runtime};

use crate::errors::AppError;

/// Returns whether a background listener is on; desktop never has one.
#[cfg(target_os = "android")]
pub async fn set_listener<R: Runtime>(
    app: &AppHandle<R>,
    enabled: bool,
) -> Result<bool, AppError> {
    use tauri::Manager;

    use crate::native_notifications::NativeNotifications;

    #[derive(serde::Serialize)]
    struct SetListenerArgs {
        enabled: bool,
    }
    #[derive(serde::Deserialize)]
    struct SetListenerResponse {
        listening: bool,
    }

    let plugin = app.state::<NativeNotifications<R>>();
    let response: SetListenerResponse = plugin
        .0
        .run_mobile_plugin_async("setListener", SetListenerArgs { enabled })
        .await
        .map_err(|error| {
            AppError::Io(std::io::Error::other(format!(
                "Could not change the notification listener: {error}"
            )))
        })?;
    Ok(response.listening)
}

#[cfg(not(target_os = "android"))]
pub async fn set_listener<R: Runtime>(
    _app: &AppHandle<R>,
    _enabled: bool,
) -> Result<bool, AppError> {
    Ok(false)
}
