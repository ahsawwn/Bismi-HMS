//! Earlier results of the same patient and test, printed on the lab report
//! (Trend column) so the doctor sees a trend without opening older reports.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use rusqlite::{params, params_from_iter, Connection};

use crate::db;
use crate::db::repositories::{lab_repo, settings_repo};
use crate::errors::AppError;
use crate::models::lab::{
    DeltaFlag, LabOrder, LabReportMeta, PriorResult, ReportLabHistory, TestHistory, TestMethod,
};
use crate::models::user::SessionUser;
use crate::services::catalog_service::interpretations;
use crate::services::{doctor_scope, document_verification, lab_ranges, lab_results, settings_service};

/// Default when `lab.delta_check_percent` is missing or unparsable.
const DEFAULT_DELTA_PERCENT: f64 = 20.0;

/// A non-existent order id, so the single-most-recent-prior lookup below
/// never excludes a real row (`priors`' `o.id <> ?` clause).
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
    let test_ids = ordered_test_ids(order);
    let meta = build_meta(conn, order, &test_ids)?;
    let interpretations_list = interpretations::reviewed_for(conn, &test_ids)?;
    // The order's own completed day (falling back to "now" only for an order not yet
    // completed) — not "now" itself. A delta must be anchored on the day the order being
    // printed/reported actually happened, so reprinting an older order after a newer one
    // already exists still finds the true, older prior instead of that later result.
    let anchor: String = conn.query_row(
        "SELECT COALESCE(completed_at, strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime'))
         FROM lab_orders WHERE id = ?1",
        params![order.id],
        |row| row.get(0),
    )?;
    let delta_flags = delta_flags_for(conn, order, &anchor)?;
    let mut tests = Vec::new();
    let Some(patient_id) = order.patient_id.filter(|_| enabled) else {
        return Ok(ReportLabHistory {
            enabled,
            count,
            tests,
            meta,
            interpretations: interpretations_list,
            delta_flags,
        });
    };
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
        meta,
        interpretations: interpretations_list,
        delta_flags,
    })
}

/// Distinct `lab_test_id`s on the order, first-seen order.
fn ordered_test_ids(order: &LabOrder) -> Vec<i64> {
    let mut seen = HashSet::new();
    order
        .items
        .iter()
        .filter(|item| seen.insert(item.lab_test_id))
        .map(|item| item.lab_test_id)
        .collect()
}

/// Sample/order sibling data for the printed report: sample type, the
/// order's collection/received/generated timestamps, referred-by, the
/// verification QR, and each test's method. Uses `order.visit_id` and
/// `order.doctor_name`, already loaded by the order read, instead of a
/// second round trip for data it already has.
fn build_meta(
    conn: &Connection,
    order: &LabOrder,
    test_ids: &[i64],
) -> Result<LabReportMeta, AppError> {
    let referred_by = Some(
        order
            .doctor_name
            .clone()
            .unwrap_or_else(|| "Self".to_owned()),
    );
    let sample_type = sample_type_for(conn, order.id)?;
    let collected_at: Option<String> = conn.query_row(
        "SELECT MIN(collected_at) FROM visit_vials WHERE visit_id = ?1",
        params![order.visit_id],
        |row| row.get(0),
    )?;
    let received_at: Option<String> = conn.query_row(
        "SELECT MIN(d.received_at) FROM external_lab_dispatches d \
         JOIN external_dispatch_vials edv ON edv.dispatch_id = d.id \
         JOIN visit_vials vv ON vv.id = edv.visit_vial_id \
         JOIN test_vial_assignments tva ON tva.visit_vial_id = vv.id \
         JOIN lab_order_items i ON i.id = tva.lab_order_item_id \
         WHERE i.lab_order_id = ?1",
        params![order.id],
        |row| row.get(0),
    )?;
    let report_generated_at = Some(chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
    let qr_data_uri = document_verification::qr("BISMI-LAB", order.id)?;
    let test_methods = test_methods_for(conn, test_ids)?;
    Ok(LabReportMeta {
        sample_type,
        collected_at,
        received_at,
        report_generated_at,
        referred_by,
        qr_data_uri,
        test_methods,
    })
}

/// Distinct, comma-joined `lab_tests.sample_type` of this order's tests;
/// `None` when none of them has one set.
fn sample_type_for(conn: &Connection, order_id: i64) -> Result<Option<String>, AppError> {
    let mut statement = conn.prepare(
        "SELECT DISTINCT t.sample_type FROM lab_order_items i \
         JOIN lab_tests t ON t.id = i.lab_test_id \
         WHERE i.lab_order_id = ?1 AND t.sample_type IS NOT NULL AND TRIM(t.sample_type) <> '' \
         ORDER BY t.sample_type",
    )?;
    let types = statement
        .query_map(params![order_id], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok((!types.is_empty()).then(|| types.join(", ")))
}

/// `lab_tests.method` for each given test id (migration 066).
fn test_methods_for(conn: &Connection, test_ids: &[i64]) -> Result<Vec<TestMethod>, AppError> {
    if test_ids.is_empty() {
        return Ok(Vec::new());
    }
    let placeholders = test_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let sql = format!("SELECT id, method FROM lab_tests WHERE id IN ({placeholders})");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(test_ids.iter()), |row| {
        Ok(TestMethod {
            lab_test_id: row.get(0)?,
            method: row.get(1)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// This order's delta flags (`compute_delta_flags`) for every numeric test
/// with a recorded, unrefused result, keyed by test code. `anchor` is the
/// order's own completed day (`history_for`'s anchor) — never "now" — so a
/// reprint of an older order still compares against its true, older prior.
fn delta_flags_for(
    conn: &Connection,
    order: &LabOrder,
    anchor: &str,
) -> Result<HashMap<String, DeltaFlag>, AppError> {
    let Some(patient_id) = order.patient_id else {
        return Ok(HashMap::new());
    };
    let mut current_results = HashMap::new();
    for item in &order.items {
        if item.result_type != "numeric" || item.refused_at.is_some() {
            continue;
        }
        let Some(code) = item.test_code.clone().filter(|code| !code.is_empty()) else {
            continue;
        };
        let Some(value) = item
            .result_value
            .as_deref()
            .and_then(|value| value.replace(',', "").parse::<f64>().ok())
            .filter(|value| value.is_finite())
        else {
            continue;
        };
        current_results.insert(code, value);
    }
    if current_results.is_empty() {
        return Ok(HashMap::new());
    }
    let test_codes: Vec<String> = current_results.keys().cloned().collect();
    // Exclude this very order: it is already saved (status/completed_at set)
    // by the time a report is printed, so without this it would otherwise
    // win its own "most recent prior" slot (0% change, never significant),
    // masking the real delta against the true previous order.
    compute_delta_flags(
        conn,
        patient_id,
        &test_codes,
        &current_results,
        Some(order.id),
        anchor,
    )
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
/// — never a panic. Wired into the printed lab report via
/// `delta_flags_for`/`history_for` (Task 8).
///
/// `exclude_order_id` leaves out one order's own rows from the "most recent
/// prior" search. `delta_flags_for` always calls this on an order already
/// saved as completed, so without excluding it, that very order would win
/// its own search (0% change, never significant) ahead of the real prior.
/// `None` keeps the original behaviour for a result not yet saved anywhere.
///
/// `anchor` is the day the "current" result belongs to — the printed order's
/// own completed day for `delta_flags_for`'s production call, "now" for a
/// result not yet saved. It must NEVER be computed independently as "now"
/// here: reprinting an older order after a newer one already exists would
/// otherwise let the lookup see (and match against) that later, "future"
/// result as if it were the most recent prior.
pub fn compute_delta_flags(
    conn: &Connection,
    patient_id: i64,
    test_codes: &[String],
    current_results: &HashMap<String, f64>,
    exclude_order_id: Option<i64>,
    anchor: &str,
) -> Result<HashMap<String, DeltaFlag>, AppError> {
    let percent_threshold = settings_repo::get(conn, "lab.delta_check_percent")?
        .and_then(|value| value.trim().parse::<f64>().ok())
        .unwrap_or(DEFAULT_DELTA_PERCENT);
    let tracked: Vec<String> = settings_repo::get(conn, "lab.delta_check_min_tests")?
        .and_then(|json| serde_json::from_str::<Vec<String>>(&json).ok())
        .unwrap_or_default();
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
            order_id: exclude_order_id.unwrap_or(NO_ORDER),
            doctor: None,
        };
        let prior_value = priors(conn, &query, anchor, 1, true)?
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
