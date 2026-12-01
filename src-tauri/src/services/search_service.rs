use std::path::Path;

use crate::db::{self, repositories::search_repo};
use crate::errors::AppError;
use crate::models::patient::Patient;
use crate::models::search::SearchResult;
use crate::models::user::SessionUser;
use crate::services::{doctor_scope, patient_service};

pub fn search(db_path: &Path, raw: &str) -> Result<Vec<SearchResult>, AppError> {
    let term = raw.trim();
    if term.len() < 2 || term.len() > 100 {
        return Ok(Vec::new());
    }
    let connection = db::open(db_path)?;
    let patients = patient_service::search_in(&connection, term, 6)?;
    let mut results: Vec<SearchResult> = patients.into_iter().map(patient_result).collect();
    results.extend(search_repo::search(&connection, term)?);
    Ok(results)
}

fn patient_result(patient: Patient) -> SearchResult {
    let identifiers: Vec<String> = [patient.cnic, patient.phone].into_iter().flatten().collect();
    SearchResult {
        id: patient.id.to_string(),
        kind: "patient".into(),
        title: patient.name,
        subtitle: Some(identifiers.join(" · ")).filter(|text| !text.is_empty()),
        route: format!("/patients/{}", patient.id),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patients_are_found_by_cnic_phone_and_name() {
        let path = std::env::temp_dir().join(format!("bismi-find-{}.db", uuid::Uuid::new_v4()));
        db::run_migrations(&path).expect("migrations");
        db::open(&path)
            .expect("open")
            .execute_batch(
                "INSERT INTO patients (id, name, cnic, phone)                    VALUES (7, 'Ayesha Khan', '35202-1234567-1', '0300-1234567'),                           (8, 'Ali_ Khan', NULL, NULL), (9, 'Alix Khan', NULL, NULL);",
            )
            .expect("seed");
        for term in ["3520212345671", "35202-1234567-1", "03001234567", "0300-1234567", "khan ay"] {
            let results = search(&path, term).expect("search");
            assert_eq!(results[0].route, "/patients/7", "{term}");
            let subtitle = results[0].subtitle.as_deref();
            assert_eq!(subtitle, Some("35202-1234567-1 · 0300-1234567"));
        }
        assert_eq!(search(&path, "Ali_").expect("search").len(), 1, "wildcards are literal");
        std::fs::remove_file(path).ok();
    }
}
