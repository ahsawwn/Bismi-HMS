use std::path::Path;

use rusqlite::Connection;

use crate::db::{self, repositories::settings_repo};
use crate::errors::AppError;

pub fn all(db_path: &Path) -> Result<Vec<(String, String)>, AppError> {
    settings_repo::all(&db::open(db_path)?)
}

pub fn get_invoice_prefix(db_path: &Path) -> Result<String, AppError> {
    prefix_from(&db::open(db_path)?)
}

pub fn prefix_from(connection: &Connection) -> Result<String, AppError> {
    let value = settings_repo::get(connection, "invoice.prefix")?
        .unwrap_or_else(|| "BCH".into())
        .trim()
        .to_uppercase();
    if value.is_empty()
        || value.len() > 10
        || !value
            .chars()
            .all(|character| character.is_ascii_uppercase() || character.is_ascii_digit())
    {
        return Err(AppError::Validation(
            "invoice.prefix must be 1-10 uppercase letters or digits".into(),
        ));
    }
    Ok(value)
}
