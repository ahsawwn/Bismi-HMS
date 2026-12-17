//! Result-entry enrichment: attaches the patient-specific reference range and
//! the missing formula inputs to each order item. Read-only; never writes.
use std::collections::HashSet;

use chrono::{Datelike, NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;
use crate::models::lab::{LabOrder, LabOrderItem, LabReferenceRange};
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

/// Strips thousands-separator commas first ("15,000" → 15000), same as
/// `lab_history.rs`'s prior-result parsing.
fn numeric_value(value: &Option<String>) -> Option<f64> {
    value
        .as_deref()
        .and_then(|v| v.replace(',', "").trim().parse::<f64>().ok())
}

fn has_number(value: &Option<String>) -> bool {
    numeric_value(value).is_some()
}

/// True when a numeric result crosses either critical bound of the resolved
/// range. False for a non-numeric result, a refused item, or when either
/// bound (or the range itself) is unset — never a panic on a text result.
fn is_critical(range: Option<&LabReferenceRange>, value: &Option<String>) -> bool {
    let Some(range) = range else { return false };
    let Some(value) = numeric_value(value) else {
        return false;
    };
    range.critical_low.is_some_and(|low| value < low)
        || range.critical_high.is_some_and(|high| value > high)
}

/// Fills `reference_range`, `is_critical` and `pending_inputs` on every item
/// of the order.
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
        item.is_critical =
            item.refused_at.is_none() && is_critical(item.reference_range.as_ref(), &item.result_value);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn range(critical_low: Option<f64>, critical_high: Option<f64>) -> LabReferenceRange {
        LabReferenceRange {
            id: 0,
            lab_test_id: 0,
            gender: None,
            age_min_months: None,
            age_max_months: None,
            min_value: Some(7.0),
            max_value: Some(55.0),
            critical_low,
            critical_high,
            text_range: None,
            unit: None,
            notes: None,
            sort_order: 0,
        }
    }

    #[test]
    fn value_below_critical_low_flags_is_critical() {
        // ALT with critical_low = 20 (hypothetical); a result of 10 is below it.
        let range = range(Some(20.0), Some(500.0));
        assert!(is_critical(Some(&range), &Some("10".into())));
        // Also crosses the high critical bound.
        assert!(is_critical(Some(&range), &Some("600".into())));
    }

    #[test]
    fn value_inside_critical_bounds_is_not_critical() {
        let range = range(Some(20.0), Some(500.0));
        assert!(!is_critical(Some(&range), &Some("120".into())));
    }

    #[test]
    fn null_critical_bounds_never_flag_critical() {
        let range = range(None, None);
        assert!(!is_critical(Some(&range), &Some("99999".into())));
        assert!(!is_critical(None, &Some("99999".into())));
        // A non-numeric (text-type) result never panics and is never critical.
        assert!(!is_critical(Some(&range), &Some("Positive".into())));
        assert!(!is_critical(Some(&range), &None));
    }

    /// A comma-formatted thousands separator must still parse, so a true critical value
    /// typed as "15,000" is not silently skipped.
    #[test]
    fn comma_formatted_value_still_parses_and_can_be_critical() {
        let range = range(Some(1_000.0), Some(10_000.0));
        assert!(is_critical(Some(&range), &Some("15,000".into())));
        assert_eq!(numeric_value(&Some("15,000".into())), Some(15000.0));
        assert!(!is_critical(Some(&range), &Some("5,000".into())));
    }
}
