//! Native half of `set_notification_listener`. On Android the Kotlin
//! `com.bismi.hospital.NativeNotificationPlugin` starts or stops
//! `NotificationStreamService`, which rings staff calls while the app is closed.
//! The plugin exposes no JS commands; only Rust calls it.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::Runtime;

#[cfg(target_os = "android")]
pub struct NativeNotifications<R: Runtime>(pub tauri::plugin::PluginHandle<R>);

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("native-notifications")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let handle = _api
                    .register_android_plugin("com.bismi.hospital", "NativeNotificationPlugin")?;
                _app.manage(NativeNotifications(handle));
            }
            Ok(())
        })
        .build()
}
