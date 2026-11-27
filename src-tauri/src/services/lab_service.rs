use std::path::Path;

use crate::db::{
    self,
    repositories::{lab_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::lab::{
    CreateLabOrder, CreateLabTest, LabOrder, LabOrderItem, LabOrderSummary, LabTest,
    RecordLabResult, SetLabOrderStatus, UpdateLabTest,
};
use crate::models::visit::CreateVisitCharge;
use crate::services::visit_service;

const STATUSES: [&str; 4] = ["ordered", "in_progress", "completed", "cancelled"];

pub fn list_tests(db_path: &Path, active_only: bool) -> Result<Vec<LabTest>, AppError> {
    lab_repo::list_tests(&db::open(db_path)?, active_only)
}

pub fn create_test(db_path: &Path, input: CreateLabTest) -> Result<LabTest, AppError> {
    validate_test(&input.name, input.price_paise, input.category.as_deref())?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let test = lab_repo::create_test(&transaction, &input)?;
    transaction.commit()?;
    Ok(test)
}

pub fn update_test(db_path: &Path, id: i64, input: UpdateLabTest) -> Result<LabTest, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    validate_test(&input.name, input.price_paise, input.category.as_deref())?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let test = lab_repo::update_test(&transaction, id, &input)?;
    transaction.commit()?;
    Ok(test)
}

pub fn list_orders(db_path: &Path) -> Result<Vec<LabOrderSummary>, AppError> {
    lab_repo::list_orders(&db::open(db_path)?, 500)
}

pub fn list_visit_orders(db_path: &Path, visit_id: i64) -> Result<Vec<LabOrder>, AppError> {
    if visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    lab_repo::list_visit_orders(&db::open(db_path)?, visit_id)
}

pub fn list_patient_orders(db_path: &Path, patient_id: i64) -> Result<Vec<LabOrder>, AppError> {
    if patient_id <= 0 {
        return Err(AppError::Validation("patientId must be positive".into()));
    }
    lab_repo::list_patient_orders(&db::open(db_path)?, patient_id)
}

pub fn get_order(db_path: &Path, id: i64) -> Result<LabOrder, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    lab_repo::find_order(&db::open(db_path)?, id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order {id}")))
}

/// Creates an order and one unpaid `lab` charge per selected test.
/// The order remains decoupled from charges: cancelling it never removes charges.
pub fn create_order(db_path: &Path, input: CreateLabOrder) -> Result<LabOrder, AppError> {
    if input.visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    if input.test_ids.is_empty() {
        return Err(AppError::Validation("select at least one lab test".into()));
    }
    if input.test_ids.len() > 100 {
        return Err(AppError::Validation("at most 100 tests per order".into()));
    }
    validate_optional(&input.notes, 500, "notes")?;

    let mut connection = db::open(db_path)?;
    visit_service::assert_mutable_on(&connection, input.visit_id)?;

    let transaction = connection.transaction()?;
    let mut tests = Vec::new();
    for test_id in &input.test_ids {
        if *test_id <= 0 {
            return Err(AppError::Validation("testId must be positive".into()));
        }
        let test = lab_repo::find_test(&transaction, *test_id)?
            .ok_or_else(|| AppError::NotFound(format!("lab test {test_id}")))?;
        if !test.active {
            return Err(AppError::Validation(format!("lab test {} is inactive", test.name)));
        }
        tests.push(test);
    }
    let order = lab_repo::create_order(&transaction, &input)?;
    for test in tests {
        visit_repo::add_charge(
            &transaction,
            &CreateVisitCharge {
                visit_id: input.visit_id,
                category: "lab".into(),
                description: test.name,
                amount_paise: test.price_paise,
                paid_method: Some("unpaid".into()),
            },
        )?;
    }
    transaction.commit()?;
    Ok(order)
}

pub fn set_order_status(
    db_path: &Path,
    id: i64,
    input: SetLabOrderStatus,
) -> Result<LabOrder, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    if !STATUSES.contains(&input.status.as_str()) {
        return Err(AppError::Validation("invalid lab order status".into()));
    }
    let mut connection = db::open(db_path)?;
    let visit_id = lab_repo::visit_id_for(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order {id}")))?;
    visit_service::assert_not_cancelled_on(&connection, visit_id)?;
    let transaction = connection.transaction()?;
    let order = lab_repo::set_status(&transaction, id, &input.status)?;
    transaction.commit()?;
    Ok(order)
}

pub fn record_result(
    db_path: &Path,
    item_id: i64,
    input: RecordLabResult,
) -> Result<LabOrderItem, AppError> {
    if item_id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    validate_optional(&input.result_value, 1000, "resultValue")?;
    validate_optional(&input.result_notes, 1000, "resultNotes")?;
    let mut connection = db::open(db_path)?;
    let order_id = lab_repo::order_id_for_item(&connection, item_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order item {item_id}")))?;
    let visit_id = lab_repo::visit_id_for(&connection, order_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order {order_id}")))?;
    visit_service::assert_not_cancelled_on(&connection, visit_id)?;
    let transaction = connection.transaction()?;
    let item = lab_repo::record_result(&transaction, item_id, &input)?;
    transaction.commit()?;
    Ok(item)
}

fn validate_test(name: &str, price_paise: i64, category: Option<&str>) -> Result<(), AppError> {
    let name = name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(AppError::Validation("name must be 1-100 characters".into()));
    }
    if !(0..=10_000_000).contains(&price_paise) {
        return Err(AppError::Validation("pricePaise must be 0-10000000".into()));
    }
    validate_optional(&category.map(str::to_owned), 100, "category")
}

fn validate_optional(value: &Option<String>, max: usize, label: &str) -> Result<(), AppError> {
    if value.as_deref().is_some_and(|value| value.trim().len() > max) {
        Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use rusqlite::params;

    use crate::db::repositories::patient_repo;
    use crate::models::patient::CreatePatient;
    use crate::models::shift::OpenShift;
    use crate::models::visit::CreateVisit;
    use crate::services::{shift_service, visit_service};

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-lab-test-{nanos}.db"))
    }

    fn seed_visit(path: &Path) -> i64 {
        db::run_migrations(path).expect("migrations");
        let patient = patient_repo::create(
            &db::open(path).expect("connection"),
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
        let shift = shift_service::open(
            path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        visit_service::create(
            path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: None,
                notes: None,
            },
        )
        .expect("visit")
        .id
    }

    #[test]
    fn lab_order_creates_unpaid_charges_but_cancels_independently() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let cbc = create_test(
            &path,
            CreateLabTest {
                name: "CBC".into(),
                category: Some("hematology".into()),
                sample_type: Some("blood".into()),
                price_paise: 25_000,
                reference_range: None,
                unit: None,
            },
        )
        .expect("test");
        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: vec![cbc.id],
                notes: None,
            },
        )
        .expect("order");
        assert_eq!(order.status, "ordered");
        assert_eq!(order.items.len(), 1);

        let connection = db::open(&path).expect("connection");
        let charges: Vec<(String, i64, Option<String>)> = {
            let mut statement = connection
                .prepare(
                    "SELECT category, amount_paise, paid_method FROM visit_charges WHERE visit_id = ?1",
                )
                .expect("prepare");
            statement
                .query_map(params![visit_id], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?))
                })
                .expect("query")
                .collect::<Result<Vec<_>, _>>()
                .expect("charges")
        };
        assert_eq!(charges.len(), 1);
        assert_eq!(charges[0].0, "lab");
        assert_eq!(charges[0].1, 25_000);
        assert_eq!(charges[0].2.as_deref(), Some("unpaid"));
        drop(connection);

        let cancelled = set_order_status(
            &path,
            order.id,
            SetLabOrderStatus {
                status: "cancelled".into(),
            },
        )
        .expect("cancel order");
        assert_eq!(cancelled.status, "cancelled");
        let detail = visit_service::get(&path, visit_id).expect("visit detail");
        assert_eq!(detail.charges.len(), 1);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn records_results_and_completes_order() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let test = create_test(
            &path,
            CreateLabTest {
                name: "Hb".into(),
                category: None,
                sample_type: None,
                price_paise: 5_000,
                reference_range: Some("12-16".into()),
                unit: Some("g/dL".into()),
            },
        )
        .expect("test");
        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: vec![test.id],
                notes: None,
            },
        )
        .expect("order");
        let item = record_result(
            &path,
            order.items[0].id,
            RecordLabResult {
                result_value: Some("13.2".into()),
                result_notes: None,
            },
        )
        .expect("result");
        assert_eq!(item.result_value.as_deref(), Some("13.2"));
        let completed = set_order_status(
            &path,
            order.id,
            SetLabOrderStatus {
                status: "completed".into(),
            },
        )
        .expect("complete");
        assert_eq!(completed.status, "completed");
        assert!(completed.completed_at.is_some());
        std::fs::remove_file(path).ok();
    }
}
