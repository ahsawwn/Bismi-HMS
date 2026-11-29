//! Validation for the structured parts of a lab test definition (code,
//! result type, formula dependencies, reference ranges) and range loading.
use rusqlite::Connection;

use crate::db::repositories::lab_repo;
use crate::errors::AppError;
use crate::models::lab::{LabReferenceRange, LabTest};
use crate::services::{lab_formula, lab_ranges};

const RESULT_TYPES: [&str; 3] = ["numeric", "text", "positive_negative"];

pub struct TestDefinition<'a> {
    pub code: Option<&'a str>,
    pub formula: Option<&'a str>,
    pub result_type: &'a str,
    pub ranges: &'a [LabReferenceRange],
}

pub fn validate(conn: &Connection, def: &TestDefinition<'_>) -> Result<(), AppError> {
    if !RESULT_TYPES.contains(&def.result_type) {
        return Err(AppError::Validation(
            "resultType must be numeric, text or positive_negative".into(),
        ));
    }
    let code = def.code.map(str::trim).filter(|c| !c.is_empty());
    if let Some(code) = code {
        let valid = code.len() <= 20
            && code
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(AppError::Validation(
                "code must be 1-20 letters, digits, '-' or '_'".into(),
            ));
        }
    }
    if let Some(formula) = def.formula.map(str::trim).filter(|f| !f.is_empty()) {
        validate_formula(conn, code, formula, def.result_type)?;
    }
    validate_ranges(def.ranges)
}

fn validate_formula(
    conn: &Connection,
    code: Option<&str>,
    formula: &str,
    result_type: &str,
) -> Result<(), AppError> {
    if result_type != "numeric" {
        return Err(AppError::Validation(
            "Only numeric tests can be calculated".into(),
        ));
    }
    let deps = lab_formula::parse_dependencies(formula);
    if deps.is_empty() {
        return Err(AppError::Validation(
            "Formula must reference at least one test".into(),
        ));
    }
    for dep in &deps {
        if code.is_some_and(|own| own.eq_ignore_ascii_case(dep)) {
            return Err(AppError::Validation(
                "Formula cannot reference itself".into(),
            ));
        }
        if lab_repo::find_test_id_by_code(conn, dep)?.is_none() {
            return Err(AppError::Validation(format!("Unknown dependency: {dep}")));
        }
    }
    Ok(())
}

fn validate_ranges(ranges: &[LabReferenceRange]) -> Result<(), AppError> {
    if ranges.len() > 30 {
        return Err(AppError::Validation("At most 30 ranges per test".into()));
    }
    for r in ranges {
        if let Some(g) = r.gender.as_deref().filter(|g| !g.is_empty()) {
            if !matches!(g, "male" | "female" | "other") {
                return Err(AppError::Validation(
                    "Range gender must be male, female or other".into(),
                ));
            }
        }
        if r.age_min_months.is_some_and(|m| m < 0) || r.age_max_months.is_some_and(|m| m < 0) {
            return Err(AppError::Validation("Range ages cannot be negative".into()));
        }
        if let (Some(min), Some(max)) = (r.min_value, r.max_value) {
            if min > max {
                return Err(AppError::Validation("Range minimum exceeds maximum".into()));
            }
        }
    }
    Ok(())
}

pub fn with_ranges(conn: &Connection, mut test: LabTest) -> Result<LabTest, AppError> {
    test.ranges = lab_ranges::list_ranges(conn, test.id)?;
    Ok(test)
}

pub fn with_ranges_all(conn: &Connection, tests: Vec<LabTest>) -> Result<Vec<LabTest>, AppError> {
    tests.into_iter().map(|t| with_ranges(conn, t)).collect()
}
