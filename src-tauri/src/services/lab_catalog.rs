//! Catalog maintenance rules: what may change on a test that already has
//! results, deleting unused tests, bulk edits and seeding the common panel.
use std::path::Path;

use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{lab_catalog_repo, lab_repo},
};
use crate::errors::AppError;
use crate::models::lab::{BulkLabTestResult, BulkLabTestUpdate, LabSeedResult, UpdateLabTest};
use crate::models::user::{Role, SessionUser};
use crate::services::{audit_service, lab_formula};

fn domain(code: &'static str, message: String) -> AppError {
    AppError::Domain { code, message }
}

fn same_code(a: Option<&str>, b: Option<&str>) -> bool {
    let norm = |c: Option<&str>| c.map(|c| c.trim().to_uppercase()).filter(|c| !c.is_empty());
    norm(a) == norm(b)
}

/// Tests whose formula uses `code`, other than `test_id` itself.
fn referencing_tests(conn: &Connection, code: &str, test_id: i64) -> Result<Vec<String>, AppError> {
    let code = code.trim().to_uppercase();
    Ok(lab_catalog_repo::formulas(conn)?
        .into_iter()
        .filter(|(id, _, formula)| {
            *id != test_id && lab_formula::parse_dependencies(formula).contains(&code)
        })
        .map(|(_, name, _)| name)
        .collect())
}

/// Codes and result types are frozen once a result exists: formulas and old
/// reports read them. A code other formulas use is frozen as well.
pub fn check_update(conn: &Connection, id: i64, input: &UpdateLabTest) -> Result<(), AppError> {
    let existing = lab_repo::find_test(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("lab test {id}")))?;
    let code_changed = !same_code(existing.code.as_deref(), input.code.as_deref());
    if existing.result_count > 0 && code_changed {
        return Err(domain(
            "LAB_CODE_LOCKED",
            format!(
                "The code of {} cannot change: {} results already use it",
                existing.name, existing.result_count
            ),
        ));
    }
    if existing.result_count > 0 && existing.result_type != input.result_type {
        return Err(domain(
            "LAB_RESULT_TYPE_LOCKED",
            format!(
                "Cannot change result type from {} to {} with existing {} results",
                label(&existing.result_type),
                label(&input.result_type),
                label(&existing.result_type)
            ),
        ));
    }
    if let Some(old) = existing.code.as_deref().filter(|_| code_changed) {
        let users = referencing_tests(conn, old, id)?;
        if !users.is_empty() {
            return Err(domain(
                "LAB_CODE_REFERENCED",
                format!("Code {old} is used in the formula of {}", users.join(", ")),
            ));
        }
    }
    Ok(())
}

fn label(result_type: &str) -> &str {
    match result_type {
        "positive_negative" => "positive/negative",
        other => other,
    }
}

/// Only a test no order, profile or formula uses can be deleted; anything
/// else is deactivated so old reports keep their rows.
pub fn delete_test(db_path: &Path, id: i64, actor: &SessionUser) -> Result<bool, AppError> {
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction()?;
    let test = lab_repo::find_test(&tx, id)?
        .ok_or_else(|| AppError::NotFound(format!("lab test {id}")))?;
    if test.order_count > 0 {
        return Err(domain(
            "LAB_TEST_IN_USE",
            format!(
                "{} has been ordered {} times. Deactivate it instead.",
                test.name, test.order_count
            ),
        ));
    }
    let profiles = lab_catalog_repo::profile_names_for_test(&tx, id)?;
    if !profiles.is_empty() {
        return Err(domain(
            "LAB_TEST_IN_PROFILE",
            format!("{} is part of {}. Remove it there first.", test.name, profiles.join(", ")),
        ));
    }
    if let Some(code) = test.code.as_deref() {
        let users = referencing_tests(&tx, code, id)?;
        if !users.is_empty() {
            return Err(domain(
                "LAB_CODE_REFERENCED",
                format!("Code {code} is used in the formula of {}", users.join(", ")),
            ));
        }
    }
    lab_catalog_repo::delete_test(&tx, id)?;
    audit_service::record_in(
        &tx,
        "lab.test.delete",
        "lab_test",
        Some(&id.to_string()),
        &format!("Deleted unused test {}", test.name),
        Some(&actor.username),
    )?;
    tx.commit()?;
    Ok(true)
}

const BULK_ACTIONS: [&str; 7] = [
    "set_price",
    "adjust_price",
    "set_category",
    "deactivate",
    "activate",
    "mark_in_house",
    "mark_external",
];

/// Rounds an adjusted price to whole rupees.
fn adjusted(price_paise: i64, percent: i64) -> i64 {
    let raw = price_paise as f64 * (100 + percent) as f64 / 100.0;
    ((raw / 100.0).round() * 100.0).max(0.0) as i64
}

pub fn bulk_update(
    db_path: &Path,
    mut input: BulkLabTestUpdate,
    actor: &SessionUser,
) -> Result<BulkLabTestResult, AppError> {
    let action = input.action.as_str();
    if !BULK_ACTIONS.contains(&action) {
        return Err(AppError::Validation("unknown bulk action".into()));
    }
    input.test_ids.sort_unstable();
    input.test_ids.dedup();
    if input.test_ids.is_empty() || input.test_ids.len() > 500 {
        return Err(AppError::Validation("select 1-500 tests".into()));
    }
    let pricing = matches!(action, "set_price" | "adjust_price");
    if pricing && actor.role != Role::Admin {
        return Err(domain("FORBIDDEN", "Only an administrator can change prices".into()));
    }
    let price = input.price_paise.unwrap_or(-1);
    if action == "set_price" && !(0..=100_000_000).contains(&price) {
        return Err(AppError::Validation("price must be between 0 and Rs 1,000,000".into()));
    }
    let percent = input.percent.unwrap_or(0);
    if action == "adjust_price" && (percent == 0 || !(-90..=500).contains(&percent)) {
        return Err(AppError::Validation("percent must be -90 to 500 and not 0".into()));
    }
    let category = input.category.as_deref().map(str::trim).filter(|c| !c.is_empty());
    if action == "set_category" && category.is_none_or(|c| c.len() > 100) {
        return Err(AppError::Validation("category must be 1-100 characters".into()));
    }
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction()?;
    for id in &input.test_ids {
        let test = lab_repo::find_test(&tx, *id)?
            .ok_or_else(|| AppError::NotFound(format!("lab test {id}")))?;
        match action {
            "set_price" => lab_catalog_repo::set_price(&tx, *id, price)?,
            "adjust_price" => {
                lab_catalog_repo::set_price(&tx, *id, adjusted(test.price_paise.unwrap_or(0), percent))?
            }
            "set_category" => lab_catalog_repo::set_category(&tx, *id, category)?,
            "mark_in_house" => lab_catalog_repo::set_external(&tx, *id, false)?,
            "mark_external" => lab_catalog_repo::set_external(&tx, *id, true)?,
            other => lab_catalog_repo::set_active(&tx, *id, other == "activate")?,
        }
    }
    let count = input.test_ids.len() as i64;
    audit_service::record_in(
        &tx,
        "lab.test.bulk",
        "lab_test",
        None,
        &format!("{action} on {count} tests"),
        Some(&actor.username),
    )?;
    tx.commit()?;
    Ok(BulkLabTestResult { updated: count })
}

/// Adds the common Pakistani panel. Codes and names already present are
/// skipped, and a seeded formula whose input was skipped is dropped too.
pub fn seed_common(db_path: &Path, actor: &SessionUser) -> Result<LabSeedResult, AppError> {
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction()?;
    let tests_before = lab_catalog_repo::count_tests(&tx)?;
    let profiles_before = lab_catalog_repo::count_profiles(&tx)?;
    let max_id = lab_catalog_repo::max_test_id(&tx)?;
    lab_catalog_repo::run_seed(&tx)?;
    let mut skipped = 0;
    for id in lab_catalog_repo::seeded_name_duplicates(&tx, max_id)? {
        lab_catalog_repo::drop_seeded(&tx, id)?;
        skipped += 1;
    }
    loop {
        let broken: Vec<i64> = lab_catalog_repo::formulas(&tx)?
            .into_iter()
            .filter(|(id, _, formula)| {
                *id > max_id
                    && lab_formula::parse_dependencies(formula)
                        .iter()
                        .any(|dep| !matches!(lab_repo::find_test_id_by_code(&tx, dep), Ok(Some(_))))
            })
            .map(|(id, _, _)| id)
            .collect();
        if broken.is_empty() {
            break;
        }
        for id in broken {
            lab_catalog_repo::drop_seeded(&tx, id)?;
            skipped += 1;
        }
    }
    let result = LabSeedResult {
        tests_added: lab_catalog_repo::count_tests(&tx)? - tests_before,
        profiles_added: lab_catalog_repo::count_profiles(&tx)? - profiles_before,
        duplicates_skipped: skipped,
    };
    audit_service::record_in(
        &tx,
        "lab.catalog.seed",
        "lab_test",
        None,
        &format!(
            "Seeded {} tests and {} profiles ({} duplicates skipped)",
            result.tests_added, result.profiles_added, result.duplicates_skipped
        ),
        Some(&actor.username),
    )?;
    tx.commit()?;
    Ok(result)
}

#[cfg(test)]
#[path = "lab_catalog_tests.rs"]
mod tests;
