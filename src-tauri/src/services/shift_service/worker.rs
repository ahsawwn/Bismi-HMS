//! Closes abandoned shifts at startup and then every 5 minutes, and pauses
//! running shifts whose owner is signed in nowhere (`session_expired`).
//! Started from app setup, so it runs whether or not the LAN server is enabled.

use std::path::PathBuf;
use std::time::Duration;

pub const INTERVAL: Duration = Duration::from_secs(5 * 60);

pub async fn run(db_path: PathBuf) {
    let mut interval = tokio::time::interval(INTERVAL);
    loop {
        // The first tick fires at once: the startup sweep after a crash.
        interval.tick().await;
        let path = db_path.clone();
        match tokio::task::spawn_blocking(move || super::pause_signed_out_shifts(&path)).await {
            Ok(Ok(ids)) if !ids.is_empty() => eprintln!("shift worker: paused signed-out {ids:?}"),
            Ok(Ok(_)) => {}
            Ok(Err(error)) => eprintln!("shift worker: {error}"),
            Err(error) => eprintln!("shift worker task failed: {error}"),
        }
        let path = db_path.clone();
        match tokio::task::spawn_blocking(move || super::auto_close_stale_shifts(&path)).await {
            Ok(Ok(ids)) if !ids.is_empty() => eprintln!("shift worker: auto-closed {ids:?}"),
            Ok(Ok(_)) => {}
            Ok(Err(error)) => eprintln!("shift worker: {error}"),
            Err(error) => eprintln!("shift worker task failed: {error}"),
        }
    }
}
