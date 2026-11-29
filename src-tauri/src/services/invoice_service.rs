use std::path::{Path, PathBuf};

use crate::db::{self, repositories::visit_repo};
use crate::errors::AppError;
use crate::models::visit::{Visit, VisitDetail};
use crate::services::report_service;

pub fn list(db_path: &Path) -> Result<Vec<Visit>, AppError> {
    visit_repo::list_invoices(&db::open(db_path)?)
}

pub fn get(db_path: &Path, id: i64) -> Result<VisitDetail, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let detail = visit_repo::find_detail(&db::open(db_path)?, id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {id}")))?;
    if detail.visit.invoice_number.is_none() {
        return Err(AppError::Domain {
            code: "INVOICE_NOT_ISSUED",
            message: "Invoice is assigned when the visit is completed".into(),
        });
    }
    Ok(detail)
}

pub fn pdf(db_path: &Path, id: i64) -> Result<PathBuf, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    report_service::invoice_pdf(db_path, id)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::db::repositories::patient_repo;
    use crate::models::patient::CreatePatient;
    use crate::models::shift::OpenShift;
    use crate::models::visit::{CreateVisit, SetVisitStatus};
    use crate::services::{patient_service, shift_service, visit_service};

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-invoice-test-{nanos}.db"))
    }

    #[test]
    fn only_completed_visits_are_listed_as_invoices() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let patient = patient_repo::create(
            &db::open(&path).expect("connection"),
            &CreatePatient {
                name: "Patient".into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: None,
                gender: None,
                date_of_birth: None,
                age_years: None,
                address: None,
                blood_group: None,
                allergies: None,
                chronic_conditions: None,
                notes: None,
            },
        )
        .expect("patient");
        let _ = patient_service::get(&path, patient.id).expect("get patient");
        let shift = shift_service::open(
            &path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let visit = visit_service::create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: None,
                notes: None,
            },
        )
        .expect("visit");
        assert!(list(&path).expect("list").is_empty());
        assert!(matches!(get(&path, visit.id), Err(AppError::Domain { .. })));

        visit_service::set_status(
            &path,
            visit.id,
            SetVisitStatus {
                status: "completed".into(),
            },
            None,
        )
        .expect("complete");
        let invoices = list(&path).expect("invoices");
        assert_eq!(invoices.len(), 1);
        assert_eq!(
            invoices[0].invoice_number.as_deref(),
            Some("BCH-20261126-0001")
        );
        assert!(get(&path, visit.id).is_ok());
        std::fs::remove_file(path).ok();
    }
}
