//! Earlier results of the same patient and test, printed on the lab report
//! (Trend column) so the doctor sees a trend without opening older reports.

use std::collections::HashMap;
use std::path::Path;

use rusqlite::{params, Connection};

use crate::db;
use crate::db::repositories::{lab_repo, settings_repo};
use crate::errors::AppError;
use crate::models::lab::{DeltaFlag, LabOrder, PriorResult, ReportLabHistory, TestHistory};
use crate::models::user::SessionUser;
use crate::services::{doctor_scope, lab_ranges, lab_results, settings_service};

/// Default when `lab.delta_check_percent` is missing or unparsable.
// No production caller reads this yet: the lab-report wiring task (Task 8/9
// of the premium-documents plan) calls `compute_delta_flags`, which uses it.
// Not dead code.
#[allow(dead_code)]
const DEFAULT_DELTA_PERCENT: f64 = 20.0;

/// A non-existent order id, so the single-most-recent-prior lookup below
/// never excludes a real row (`priors`' `o.id <> ?` clause).
// Same as above: used only by `compute_delta_flags`, not wired in yet.
#[allow(dead_code)]
const NO_ORDER: i64 = 0;

/// Older results are clinical noise.
const WINDOW: &str = "-5 years";

pub fn get_lab_history_for_report(
    db_path: &Path,
    lab_order_id: i64,
    actor: &SessionUser,
) -> Result<ReportLabHistory, AppError> {
    let conn = db::open(db_path)?;
    let order = crate::db::repositories::lab_repo::find_order(&conn, lab_order_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order {lab_order_id}")))?;
    doctor_scope::ensure_visit_access(&conn, actor, order.visit_id)?;
    history_for(&conn, &order, doctor_scope::scope(actor))
}

/// Shared with the Rust lab table, which has no actor of its own.
pub fn history_for(
    conn: &Connection,
    order: &LabOrder,
    doctor: Option<i64>,
) -> Result<ReportLabHistory, AppError> {
    let enabled = settings_service::show_prior_results(conn)?;
    let count = settings_service::prior_results_count(conn)?;
    let mut tests = Vec::new();
    let Some(patient_id) = order.patient_id.filter(|_| enabled) else {
        return Ok(ReportLabHistory {
            enabled,
            count,
            tests,
        });
    };
    let anchor: String = conn.query_row(
        "SELECT COALESCE(completed_at, strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime'))
         FROM lab_orders WHERE id = ?1",
        params![order.id],
        |row| row.get(0),
    )?;
    let mut seen = std::collections::HashSet::new();
    for item in &order.items {
        let trended = matches!(item.result_type.as_str(), "numeric" | "positive_negative");
        if !trended || !seen.insert(item.lab_test_id) {
            continue;
        }
        let query = Query {
            patient_id,
            test_id: item.lab_test_id,
            order_id: order.id,
            doctor,
        };
        let numeric = item.result_type == "numeric";
        let prior_results = priors(conn, &query, &anchor, count, numeric)?;
        if prior_results.is_empty() {
            continue;
        }
        tests.push(TestHistory {
            lab_test_id: item.lab_test_id,
            test_code: item.test_code.clone().unwrap_or_default(),
            test_name: item.test_name.clone(),
            result_type: item.result_type.clone(),
            prior_results,
        });
    }
    Ok(ReportLabHistory {
        enabled,
        count,
        tests,
    })
}

struct Query {
    patient_id: i64,
    test_id: i64,
    order_id: i64,
    doctor: Option<i64>,
}

/// Completed, unrefused, non-blank results before the anchor, oldest first.
fn priors(
    conn: &Connection,
    query: &Query,
    anchor: &str,
    limit: u8,
    numeric: bool,
) -> Result<Vec<PriorResult>, AppError> {
    let mut statement = conn.prepare(
        "SELECT o.id, o.completed_at, TRIM(i.result_value)
         FROM lab_order_items i
         JOIN lab_orders o ON o.id = i.lab_order_id
         JOIN visits v ON v.id = o.visit_id
         WHERE v.patient_id = ?1 AND i.lab_test_id = ?2 AND o.id <> ?3
           AND o.status = 'completed' AND o.completed_at IS NOT NULL
           AND i.refused_at IS NULL AND TRIM(COALESCE(i.result_value, '')) <> ''
           AND (o.completed_at < ?4 OR (o.completed_at = ?4 AND o.id < ?3))
           AND o.completed_at >= datetime(?4, ?5)
           AND (?6 IS NULL OR v.doctor_id = ?6)
         ORDER BY o.completed_at DESC, o.id DESC
         LIMIT ?7",
    )?;
    let rows = statement
        .query_map(
            params![
                query.patient_id,
                query.test_id,
                query.order_id,
                anchor,
                WINDOW,
                query.doctor,
                limit
            ],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    let mut results = Vec::with_capacity(rows.len());
    for (order_id, completed_at, value) in rows.into_iter().rev() {
        let numeric_value = numeric
            .then(|| value.replace(',', "").parse::<f64>().ok())
            .flatten()
            .filter(|number| number.is_finite());
        let flag = match numeric_value {
            Some(number) => flag_of(conn, order_id, query.test_id, number)?,
            None => None,
        };
        results.push(PriorResult {
            order_date: completed_at.chars().take(10).collect(),
            result_value: value,
            numeric_value,
            flag,
        });
    }
    Ok(results)
}

/// Against the range that applied to the patient at that order.
fn flag_of(
    conn: &Connection,
    order_id: i64,
    test_id: i64,
    value: f64,
) -> Result<Option<String>, AppError> {
    let (gender, age) = lab_results::patient_profile(conn, order_id)?;
    let Some(range) = lab_ranges::resolve_reference_range(conn, test_id, gender.as_deref(), age)?
    else {
        return Ok(None);
    };
    if range.min_value.is_none() && range.max_value.is_none() {
        return Ok(None);
    }
    let flag = if range.min_value.is_some_and(|min| value < min) {
        "LOW"
    } else if range.max_value.is_some_and(|max| value > max) {
        "HIGH"
    } else {
        "Normal"
    };
    Ok(Some(flag.into()))
}

/// Flags a current result against the single most recent prior result of
/// the same patient and test, for the delta-change check (e.g. creatinine,
/// Hb, K after a sudden jump). Both `lab.delta_check_percent` and
/// `lab.delta_check_min_tests` are this function's own inputs (per the task
/// brief's "Consumes" list): the tracked-test codes are the intersection of
/// the caller's `test_codes` and the configured `lab.delta_check_min_tests`
/// JSON array, so this function is the single source of truth for which
/// tests get delta-checked regardless of what a future caller passes. A
/// missing/unparsable `lab.delta_check_min_tests` means no test is tracked
/// (fail closed, same spirit as the rest of this file's settings reads).
///
/// A code absent from `current_results`, not in the configured tracked
/// list, with no catalogue test, with no prior result, or whose prior value
/// is exactly `0` (division by zero) is simply left out of the returned map
/// — never a panic.
// No production caller reads this yet: the lab-report wiring task (Task 8/9
// of the premium-documents plan) calls it from the lab result save path.
// Not dead code — see lab_history_tests.rs for callers.
#[allow(dead_code)]
pub fn compute_delta_flags(
    conn: &Connection,
    patient_id: i64,
    test_codes: &[String],
    current_results: &HashMap<String, f64>,
) -> Result<HashMap<String, DeltaFlag>, AppError> {
    let percent_threshold = settings_repo::get(conn, "lab.delta_check_percent")?
        .and_then(|value| value.trim().parse::<f64>().ok())
        .unwrap_or(DEFAULT_DELTA_PERCENT);
    let tracked: Vec<String> = settings_repo::get(conn, "lab.delta_check_min_tests")?
        .and_then(|json| serde_json::from_str::<Vec<String>>(&json).ok())
        .unwrap_or_default();
    let anchor: String = conn.query_row(
        "SELECT strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')",
        [],
        |row| row.get(0),
    )?;
    let mut flags = HashMap::new();
    for code in test_codes {
        if !tracked.iter().any(|tracked_code| tracked_code == code) {
            continue;
        }
        let Some(&current) = current_results.get(code) else {
            continue;
        };
        let Some(test_id) = lab_repo::find_test_id_by_code(conn, code)? else {
            continue;
        };
        let query = Query {
            patient_id,
            test_id,
            order_id: NO_ORDER,
            doctor: None,
        };
        let prior_value = priors(conn, &query, &anchor, 1, true)?
            .into_iter()
            .next()
            .and_then(|prior| prior.numeric_value);
        let Some(prior) = prior_value.filter(|value| *value != 0.0) else {
            continue;
        };
        let percent_change = (current - prior).abs() / prior.abs() * 100.0;
        flags.insert(
            code.clone(),
            DeltaFlag {
                percent_change,
                significant: percent_change >= percent_threshold,
            },
        );
    }
    Ok(flags)
}

#[cfg(test)]
#[path = "lab_history_tests.rs"]
mod tests;
