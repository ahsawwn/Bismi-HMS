//! Native half of `save_pdf_and_open`. On Android the Kotlin
//! `com.bismi.hospital.PdfViewerPlugin` turns a cache file into a FileProvider
//! `content://` URI and fires `ACTION_VIEW`, so the phone's own PDF viewer
//! opens it (and can share or save it). Desktop registers no native half:
//! `pdf_open_service` falls back to `tauri-plugin-opener` there.
//! The plugin exposes no JS commands; only Rust calls it.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::Runtime;

#[cfg(target_os = "android")]
pub struct PdfViewer<R: Runtime>(pub tauri::plugin::PluginHandle<R>);

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("pdf-viewer")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let handle =
                    _api.register_android_plugin("com.bismi.hospital", "PdfViewerPlugin")?;
                _app.manage(PdfViewer(handle));
            }
            Ok(())
        })
        .build()
}
