//! Checks GitHub Releases (via the Tauri updater plugin) for a newer desktop
//! build and, on an admin's explicit click, downloads and installs it. The
//! plugin itself never auto-checks or auto-installs (`tauri.conf.json` sets
//! no `active`/`dialog` key) — this module is the only thing that calls it,
//! and only when asked.
//!
//! IPC-only: never dispatched over HTTP. The reception PC is the LAN server,
//! so applying an update restarts it and briefly disconnects every phone —
//! that must stay a deliberate, logged-in-admin action, not something a
//! phone or a background timer can trigger.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Runtime};
use tauri_plugin_store::StoreExt;
use tauri_plugin_updater::UpdaterExt;

use crate::errors::AppError;

const STORE_FILE: &str = "update.json";
const LAST_CHECK_KEY: &str = "lastCheck";
const APPLIED_VERSION_KEY: &str = "appliedVersion";
const CHECK_TIMEOUT: Duration = Duration::from_secs(10);

/// Guards against a double-click starting two installs at once. A single
/// desktop process only ever runs one update at a time, so a static is
/// enough — this is never shared across machines or processes.
static INSTALL_IN_PROGRESS: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub available: bool,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub notes: Option<String>,
    pub pub_date: Option<String>,
    pub last_checked: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub downloaded: usize,
    pub total: Option<u64>,
}

fn write_last_checked<R: Runtime>(app: &AppHandle<R>, when: &str) {
    if let Ok(store) = app.store(STORE_FILE) {
        store.set(LAST_CHECK_KEY, Value::String(when.to_owned()));
        let _ = store.save();
    }
}

/// Records the version an install just applied, so the next boot can show a
/// one-time "Updated to v{version}" toast by comparing it against the
/// running version.
pub fn mark_applied<R: Runtime>(app: &AppHandle<R>, version: &str) {
    if let Ok(store) = app.store(STORE_FILE) {
        store.set(APPLIED_VERSION_KEY, Value::String(version.to_owned()));
        let _ = store.save();
    }
}

/// The version a prior install applied, if this boot hasn't reported it yet.
/// Callers should clear it (set to the empty string) once shown.
pub fn take_applied_version<R: Runtime>(app: &AppHandle<R>) -> Option<String> {
    let store = app.store(STORE_FILE).ok()?;
    let applied = store.get(APPLIED_VERSION_KEY).and_then(|v| v.as_str().map(str::to_owned));
    if applied.is_some() {
        store.set(APPLIED_VERSION_KEY, Value::String(String::new()));
        let _ = store.save();
    }
    applied.filter(|v| !v.is_empty())
}

/// Never errors: offline, no internet at the hospital, or GitHub unreachable
/// all resolve to `available: false`, same as "no update exists yet".
pub async fn check_for_update<R: Runtime>(app: &AppHandle<R>) -> Result<UpdateInfo, AppError> {
    let current_version = app.package_info().version.to_string();
    let now = now_iso();

    let updater = app.updater().map_err(|error| {
        eprintln!("update check: updater unavailable: {error}");
        error.to_string()
    });

    let checked = match updater {
        Ok(updater) => match tokio::time::timeout(CHECK_TIMEOUT, updater.check()).await {
            Ok(Ok(result)) => Some(result),
            Ok(Err(error)) => {
                eprintln!("update check failed: {error}");
                None
            }
            Err(_elapsed) => {
                eprintln!("update check timed out after {CHECK_TIMEOUT:?}");
                None
            }
        },
        Err(_) => None,
    };

    write_last_checked(app, &now);

    let info = match checked.flatten() {
        Some(update) => UpdateInfo {
            available: true,
            current_version,
            latest_version: Some(update.version),
            notes: update.body,
            pub_date: update.date.map(|d| d.to_string()),
            last_checked: Some(now),
        },
        None => UpdateInfo {
            available: false,
            current_version,
            latest_version: None,
            notes: None,
            pub_date: None,
            last_checked: Some(now),
        },
    };
    Ok(info)
}

/// Downloads and installs the available update, emitting `update:progress`
/// as bytes arrive and `update:ready_to_restart` once the installer has run.
/// Never crashes the app: on failure the current build keeps running and the
/// caller sees the error.
pub async fn apply_update<R: Runtime>(app: &AppHandle<R>) -> Result<(), AppError> {
    if INSTALL_IN_PROGRESS.swap(true, Ordering::SeqCst) {
        return Err(AppError::Domain {
            code: "UPDATE_IN_PROGRESS",
            message: "An update is already downloading or installing".into(),
        });
    }

    let result = run_apply(app).await;
    INSTALL_IN_PROGRESS.store(false, Ordering::SeqCst);
    result
}

async fn run_apply<R: Runtime>(app: &AppHandle<R>) -> Result<(), AppError> {
    let updater = app
        .updater()
        .map_err(|error| AppError::Domain { code: "UPDATE_UNAVAILABLE", message: error.to_string() })?;

    let update = updater
        .check()
        .await
        .map_err(|error| AppError::Domain { code: "UPDATE_CHECK_FAILED", message: error.to_string() })?
        .ok_or_else(|| AppError::Domain {
            code: "UPDATE_NOT_AVAILABLE",
            message: "No update is available right now".into(),
        })?;

    let version = update.version.clone();
    let app_for_progress = app.clone();
    let mut downloaded = 0usize;

    update
        .download_and_install(
            move |chunk_len, total| {
                downloaded += chunk_len;
                let _ = app_for_progress.emit(
                    "update:progress",
                    UpdateProgress { downloaded, total },
                );
            },
            || {},
        )
        .await
        .map_err(|error| AppError::Domain { code: "UPDATE_INSTALL_FAILED", message: error.to_string() })?;

    mark_applied(app, &version);
    let _ = app.emit("update:ready_to_restart", Value::String(version));
    Ok(())
}

fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339()
}
