//! Earlier results of the same patient and test, printed on the lab report
//! (Trend column) so the doctor sees a trend without opening older reports.

use std::path::Path;

use rusqlite::{params, Connection};

use crate::db;
use crate::errors::AppError;
use crate::models::lab::{LabOrder, PriorResult, ReportLabHistory, TestHistory};
use crate::models::user::SessionUser;
use crate::services::{doctor_scope, lab_ranges, lab_results, settings_service};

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

#[cfg(test)]
#[path = "lab_history_tests.rs"]
mod tests;
