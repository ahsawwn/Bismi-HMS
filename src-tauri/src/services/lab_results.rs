//! Result-entry enrichment: attaches the patient-specific reference range and
//! the missing formula inputs to each order item. Read-only; never writes.
use std::collections::HashSet;

use chrono::{Datelike, NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;
use crate::models::lab::{LabOrder, LabOrderItem};
use crate::services::lab_formula::parse_dependencies;
use crate::services::lab_ranges::resolve_reference_range;

/// Gender (lowercase) and age in months of the patient behind a lab order.
/// Age prefers the date of birth; otherwise `age_years * 12`.
pub fn patient_profile(
    conn: &Connection,
    order_id: i64,
) -> Result<(Option<String>, Option<i64>), AppError> {
    let row: Option<(Option<String>, Option<String>, Option<i64>)> = conn
        .query_row(
            "SELECT COALESCE(p.gender, v.patient_gender), p.date_of_birth,
                    COALESCE(p.age_years, v.patient_age)
             FROM lab_orders o JOIN visits v ON v.id = o.visit_id
             LEFT JOIN patients p ON p.id = v.patient_id
             WHERE o.id = ?1",
            params![order_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((gender, dob, age_years)) = row else {
        return Ok((None, None));
    };
    let from_dob = dob
        .and_then(|d| NaiveDate::parse_from_str(d.get(..10).unwrap_or(&d), "%Y-%m-%d").ok())
        .map(|d| {
            let today = Utc::now().date_naive();
            let mut months =
                (today.year() - d.year()) as i64 * 12 + today.month() as i64 - d.month() as i64;
            if today.day() < d.day() {
                months -= 1;
            }
            months.max(0)
        });
    Ok((
        gender.map(|g| g.to_lowercase()),
        from_dob.or(age_years.map(|y| y * 12)),
    ))
}

fn has_number(value: &Option<String>) -> bool {
    value
        .as_deref()
        .is_some_and(|v| v.trim().parse::<f64>().is_ok())
}

/// Fills `reference_range` and `pending_inputs` on every item of the order.
pub fn enrich_order(conn: &Connection, order: &mut LabOrder) -> Result<(), AppError> {
    let (gender, age) = patient_profile(conn, order.id)?;
    let done: HashSet<String> = order
        .items
        .iter()
        .filter(|i| i.refused_at.is_none() && has_number(&i.result_value))
        .filter_map(|i| i.test_code.clone())
        .collect();
    for item in &mut order.items {
        item.reference_range =
            resolve_reference_range(conn, item.lab_test_id, gender.as_deref(), age)?;
        if let Some(formula) = item.formula.as_deref().filter(|f| !f.trim().is_empty()) {
            item.pending_inputs = parse_dependencies(formula)
                .into_iter()
                .filter(|code| !done.contains(code))
                .collect();
        }
    }
    Ok(())
}

pub fn enrich_orders(conn: &Connection, orders: &mut [LabOrder]) -> Result<(), AppError> {
    orders
        .iter_mut()
        .try_for_each(|order| enrich_order(conn, order))
}

/// Enriches a single item by enriching its whole order (inputs live on siblings).
pub fn enrich_item(conn: &Connection, item: LabOrderItem) -> Result<LabOrderItem, AppError> {
    let Some(mut order) = crate::db::repositories::lab_repo::find_order(conn, item.lab_order_id)?
    else {
        return Ok(item);
    };
    enrich_order(conn, &mut order)?;
    Ok(order
        .items
        .into_iter()
        .find(|i| i.id == item.id)
        .unwrap_or(item))
}
