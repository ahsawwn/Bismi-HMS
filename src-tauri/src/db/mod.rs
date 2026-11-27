pub mod migrations;
pub mod repositories;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::errors::AppError;
use crate::models::session::Session;

#[derive(Debug, Clone)]
pub struct AppState {
    pub db_path: PathBuf,
    pub session: Arc<Mutex<Option<Session>>>,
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
    connection.busy_timeout(std::time::Duration::from_secs(5))?;
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(connection)
}

pub fn run_migrations(path: &Path) -> Result<(), AppError> {
    let mut connection = open(path)?;
    migrations::run(&mut connection)
}
