//! Whether the Bismi defaults may load (fresh install) or already did.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

use crate::db;
use crate::errors::AppError;

use super::data;

pub const LOADED_KEY: &str = "setup.bismi_defaults_loaded";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedStatus {
    pub loaded: bool,
    /// When the `seed.loaded` audit row was written (UTC).
    pub loaded_at: Option<String>,
    /// True only on a fresh install: nothing but the admin exists.
    pub can_load: bool,
    /// What the seed would create, for the wizard's confirmation.
    pub preview: SeedPreview,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewItem {
    pub name: &'static str,
    pub detail: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedPreview {
    pub doctors: Vec<PreviewItem>,
    pub staff: Vec<PreviewItem>,
    pub wards: Vec<PreviewItem>,
    pub total_beds: usize,
    pub default_password: &'static str,
}

fn preview() -> SeedPreview {
    let item = |name, detail: String| PreviewItem { name, detail };
    SeedPreview {
        doctors: data::DOCTORS.iter().map(|d| item(d.name, d.specialty.to_string())).collect(),
        staff: data::STAFF.iter().map(|s| item(s.name, s.notes.unwrap_or(s.user_role).to_string())).collect(),
        wards: data::WARDS.iter().map(|w| item(w.name, format!("{} bed{}", w.beds, if w.beds == 1 { "" } else { "s" }))).collect(),
        total_beds: data::WARDS.iter().map(|w| w.beds).sum(),
        default_password: data::DEFAULT_PASSWORD,
    }
}

pub fn status(db_path: &Path) -> Result<SeedStatus, AppError> {
    let connection = db::open(db_path)?;
    let loaded_at: Option<String> = connection
        .query_row(
            "SELECT created_at FROM audit_log WHERE event_type = 'seed.loaded' \
             ORDER BY id DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    Ok(SeedStatus {
        loaded: is_already_seeded_in(&connection)?,
        loaded_at,
        can_load: refusal(&connection)?.is_none(),
        preview: preview(),
    })
}

pub fn is_already_seeded(db_path: &Path) -> Result<bool, AppError> {
    is_already_seeded_in(&db::open(db_path)?)
}

pub fn is_already_seeded_in(connection: &Connection) -> Result<bool, AppError> {
    let value: Option<String> = connection
        .query_row("SELECT value FROM settings WHERE key = ?1", [LOADED_KEY], |row| row.get(0))
        .optional()?;
    Ok(value.as_deref() == Some("true"))
}

/// Why the seed may not run here, or `None` on a fresh install.
pub fn refusal(connection: &Connection) -> Result<Option<String>, AppError> {
    let count = |table: &str| -> Result<i64, AppError> {
        Ok(connection.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| row.get(0))?)
    };
    let (users, doctors, wards, staff) = (count("users")?, count("doctors")?, count("wards")?, count("staff")?);
    if is_already_seeded_in(connection)? || users > 1 || doctors > 0 || wards > 0 || staff > 0 {
        return Ok(Some(format!(
            "Database already has data ({users} users, {doctors} doctors, {wards} wards, {staff} staff). \
             The Bismi defaults only load on a fresh install. Add records manually in Settings, \
             or delete the database file and reinstall to start over."
        )));
    }
    Ok(None)
}

