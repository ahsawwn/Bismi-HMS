//! Every minute: open tasks past `expires_at` become `expired` and their
//! creator is told. Started from app setup, so it runs with the LAN server off.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::db::{self, repositories::task_repo};
use crate::errors::AppError;
use crate::services::events::EventBus;

use super::notify;

pub const INTERVAL: Duration = Duration::from_secs(60);

/// Whether a stored UTC stamp (`YYYY-MM-DD HH:MM:SS`) is in the past.
pub fn is_past(stamp: Option<&str>) -> bool {
    let Some(stamp) = stamp else { return false };
    chrono::NaiveDateTime::parse_from_str(stamp, "%Y-%m-%d %H:%M:%S")
        .map(|at| at <= chrono::Utc::now().naive_utc())
        .unwrap_or(false)
}

pub fn expire_overdue_tasks(db_path: &Path, events: &EventBus) -> Result<usize, AppError> {
    let connection = db::open(db_path)?;
    let ids = task_repo::expire_overdue(&connection)?;
    for id in &ids {
        let Some(task) = task_repo::find(&connection, *id)? else { continue };
        task_repo::log_event(&connection, *id, "expired", task.created_by, None)?;
        notify::expired(db_path, events, &task);
    }
    Ok(ids.len())
}

pub async fn run(db_path: PathBuf, events: EventBus) {
    let mut interval = tokio::time::interval(INTERVAL);
    loop {
        interval.tick().await;
        let path = db_path.clone();
        let bus = events.clone();
        match tokio::task::spawn_blocking(move || expire_overdue_tasks(&path, &bus)).await {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => eprintln!("task expiry worker: {error}"),
            Err(error) => eprintln!("task expiry worker task failed: {error}"),
        }
    }
}
