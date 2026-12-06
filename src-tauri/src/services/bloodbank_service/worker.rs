//! Hourly: marks units past their expiry date as expired. Started from app
//! setup (not the LAN server), so it runs with `server.enabled` off.

use std::path::PathBuf;
use std::time::Duration;

pub const INTERVAL: Duration = Duration::from_secs(60 * 60);

pub async fn run(db_path: PathBuf) {
    let mut interval = tokio::time::interval(INTERVAL);
    loop {
        interval.tick().await;
        let path = db_path.clone();
        match tokio::task::spawn_blocking(move || super::expire_stale_units(&path)).await {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => eprintln!("blood bank expiry worker: {error}"),
            Err(error) => eprintln!("blood bank expiry worker task failed: {error}"),
        }
    }
}
