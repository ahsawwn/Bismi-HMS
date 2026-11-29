pub mod migrations;
pub mod repositories;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::errors::AppError;
use crate::models::session::Session;
use crate::services::events::EventBus;

#[derive(Debug, Clone)]
pub struct AppState {
    pub db_path: PathBuf,
    pub session: Arc<Mutex<Option<Session>>>,
    /// Real-time event channel feeding `GET /api/events` (created once at boot).
    pub events: EventBus,
}

pub fn database_path() -> Result<PathBuf, AppError> {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(|_| PathBuf::from("."));

    let directory = base.join("bismi-complex-hospital");
    std::fs::create_dir_all(&directory)?;
    Ok(directory.join("bismi.db"))
}

pub fn open(path: &Path) -> Result<Connection, AppError> {
    let connection = Connection::open(path)?;
    connection.busy_timeout(std::time::Duration::from_secs(15))?;
    // WAL lets LAN browsers and the desktop app read while another client
    // writes. NORMAL keeps fsyncs low without risking corruption on power loss.
    connection.execute_batch(
        "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;",
    )?;
    Ok(connection)
}

pub fn run_migrations(path: &Path) -> Result<(), AppError> {
    let mut connection = open(path)?;
    migrations::run(&mut connection)
}
