use std::path::Path;

use crate::db::{self, repositories::search_repo};
use crate::errors::AppError;
use crate::models::search::SearchResult;

pub fn search(db_path: &Path, raw: &str) -> Result<Vec<SearchResult>, AppError> {
    let term = raw.trim();
    if term.len() < 2 || term.len() > 100 {
        return Ok(Vec::new());
    }
    search_repo::search(&db::open(db_path)?, term)
}
