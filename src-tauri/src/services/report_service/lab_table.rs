//! The laboratory results table of the Rust lab report and the visit packet.

use rusqlite::Connection;

use crate::db::repositories::lab_repo;
use crate::errors::AppError;
use crate::models::lab::{LabOrder, LabOrderItem, LabReferenceRange};
use crate::models::lab::{ReportLabHistory, TestHistory};
use crate::reports::pdf::PdfReport;
use crate::services::{lab_history, lab_results};

/// Needs the order's resolved ranges, so it fills them in first.
pub(super) fn write_lab_table(
    pdf: &mut PdfReport,
    connection: &Connection,
    order: &mut LabOrder,
) -> Result<(), AppError> {
    lab_results::enrich_order(connection, order)?;
    let history = lab_history::history_for(connection, order, None)?;
    // Blank on every row would only squeeze the other columns.
    let trend = !history.tests.is_empty();
    let mut rows = Vec::with_capacity(order.items.len());
    for item in &order.items {
        let result = match &item.refused_reason {
            Some(reason) => format!("REFUSED: {reason}"),
            None => match item.result_value.as_deref() {
                Some(value) => match flag_of(item.reference_range.as_ref(), value) {
                    Some(flag) => format!("{value} {flag}"),
                    None => value.to_owned(),
                },
                None => "—".into(),
            },
        };
        let mut row = vec![
            item.test_name.clone(),
            result,
            reference(connection, item)?,
            item.result_notes.clone().unwrap_or_else(|| "—".into()),
            item.completed_at.clone().unwrap_or_else(|| "—".into()),
        ];
        if trend {
            let current = item
                .refused_at
                .is_none()
                .then_some(item.result_value.as_deref())
                .flatten();
            let prior = history
                .tests
                .iter()
                .find(|test| test.lab_test_id == item.lab_test_id);
            row.insert(
                4,
                prior
                    .map(|test| trend_text(test, current))
                    .unwrap_or_default(),
            );
        }
        rows.push(row);
    }
    if trend {
        pdf.table(
            &["Test", "Result", "Reference", "Notes", "Trend", "Completed"],
            &rows,
            &[30.0, 22.0, 36.0, 20.0, 40.0, 26.0],
        );
    } else {
        pdf.table(
            &["Test", "Result", "Reference", "Notes", "Completed"],
            &rows,
            &[36.0, 34.0, 40.0, 28.0, 36.0],
        );
    }
    if let Some(note) = prior_dates_note(&history) {
        pdf.note(&note);
    }
    Ok(())
}

/// LOW/HIGH for a numeric result outside the order's resolved range, as the
/// pdfme report prints it; nothing for normal, text or range-less results.
pub(super) fn flag_of(range: Option<&LabReferenceRange>, value: &str) -> Option<&'static str> {
    let value: f64 = value.trim().parse().ok()?;
    let range = range?;
    if range.min_value.is_some_and(|min| value < min) {
        Some("LOW")
    } else if range.max_value.is_some_and(|max| value > max) {
        Some("HIGH")
    } else {
        None
    }
}

/// Same wording as `trendText` in the SPA's `labReport/trend.ts`: two or more
/// numeric priors run into today's value; one prior, or a positive/negative
/// test, prints as "Previous: …".
pub(super) fn trend_text(test: &TestHistory, current: Option<&str>) -> String {
    let priors = &test.prior_results;
    let Some(last) = priors.last() else {
        return String::new();
    };
    if test.result_type != "numeric" || priors.len() == 1 {
        return format!("Previous: {}", last.result_value);
    }
    let mut values: Vec<&str> = priors
        .iter()
        .map(|prior| prior.result_value.as_str())
        .collect();
    if let Some(value) = current.map(str::trim).filter(|value| !value.is_empty()) {
        values.push(value);
    }
    values.join(" → ")
}

/// "Prior results shown from: 01-Sep-2025, 15-Nov-2025", or None without priors.
pub(super) fn prior_dates_note(history: &ReportLabHistory) -> Option<String> {
    let mut dates: Vec<&str> = history
        .tests
        .iter()
        .flat_map(|test| {
            test.prior_results
                .iter()
                .map(|prior| prior.order_date.as_str())
        })
        .collect();
    dates.sort_unstable();
    dates.dedup();
    if dates.is_empty() {
        return None;
    }
    let shown: Vec<String> = dates
        .iter()
        .map(|date| {
            chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
                .map(|day| day.format("%d-%b-%Y").to_string())
                .unwrap_or_else(|_| (*date).to_owned())
        })
        .collect();
    Some(format!("Prior results shown from: {}", shown.join(", ")))
}

/// Same wording as `referenceOf` in the SPA's `lab-report-input.ts`. The unit
/// is added here because this table has no unit column.
fn reference(connection: &Connection, item: &LabOrderItem) -> Result<String, AppError> {
    match item.result_type.as_str() {
        // `text_range` lists the possible answers, not the expected one.
        "positive_negative" => return Ok("Expected: Negative".into()),
        "numeric" => {}
        _ => return Ok(String::new()),
    }
    let test = lab_repo::find_test(connection, item.lab_test_id)?;
    let range = item.reference_range.as_ref();
    let resolved = range.and_then(|range| match (range.min_value, range.max_value) {
        (Some(min), Some(max)) => Some(format!("{min} – {max}")),
        (None, Some(max)) => Some(format!("< {max}")),
        (Some(min), None) => Some(format!("> {min}")),
        (None, None) => range
            .text_range
            .as_ref()
            .map(|text| text.replace('|', " / ")),
    });
    let catalog = || test.as_ref().and_then(|test| test.reference_range.clone());
    let Some(text) = resolved.or_else(catalog) else {
        return Ok(String::new());
    };
    let unit = range
        .and_then(|range| range.unit.clone())
        .or_else(|| test.as_ref().and_then(|test| test.unit.clone()));
    Ok(match unit {
        Some(unit) => format!("{text} {unit}"),
        None => text,
    })
}

#[cfg(test)]
#[path = "lab_table_tests.rs"]
mod tests;
