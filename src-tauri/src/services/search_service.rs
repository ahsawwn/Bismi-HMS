use std::path::Path;

use crate::db::{self, repositories::search_repo};
use crate::errors::AppError;
use crate::models::search::SearchResult;
use crate::models::user::SessionUser;
use crate::services::doctor_scope;

pub fn search(db_path: &Path, raw: &str) -> Result<Vec<SearchResult>, AppError> {
    let term = raw.trim();
    if term.len() < 2 || term.len() > 100 {
        return Ok(Vec::new());
    }
    search_repo::search(&db::open(db_path)?, term)
}

/// Doctors only get hits for their own patients and visits (plus reference data).
pub fn search_for(
    db_path: &Path,
    raw: &str,
    actor: &SessionUser,
) -> Result<Vec<SearchResult>, AppError> {
    let results = search(db_path, raw)?;
    let Some(doctor_id) = doctor_scope::scope(actor) else {
        return Ok(results);
    };
    let conn = db::open(db_path)?;
    let patients = doctor_scope::doctor_patient_ids(&conn, doctor_id)?;
    let visits = doctor_scope::doctor_visit_ids(&conn, doctor_id)?;
    let allowed = |r: &SearchResult| {
        let id = r.id.parse::<i64>().unwrap_or(-1);
        match r.kind.as_str() {
            "patient" => patients.contains(&id),
            "visit" => visits.contains(&id),
            "lab_test" | "doctor" => true,
            _ => false,
        }
    };
    Ok(results.into_iter().filter(|r| allowed(r)).collect())
}
