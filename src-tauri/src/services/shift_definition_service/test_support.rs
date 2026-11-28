use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::db;

pub fn test_db_path(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("bch-shift-{name}-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    path
}
