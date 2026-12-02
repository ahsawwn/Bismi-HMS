//! Night pharmacy PDF (A4): cycle totals for a day or a month, each cycle's
//! items, and the discrepancy section (received − dispensed − discarded −
//! returned − on hand, which is zero for a clean cycle).

use std::path::{Path, PathBuf};

use chrono::NaiveDate;

use crate::db::{self, repositories::night_cycle_repo};
use crate::errors::AppError;
use crate::models::night_pharmacy::DiscrepancyLine;
use crate::models::report::DateRange;
use crate::reports::pdf::format_pkr;
use crate::services::report_service::{branded, finish_in};

/// Parses and orders a `YYYY-MM-DD` range of at most 366 days.
pub(super) fn range(from: &str, to: &str) -> Result<(String, String), AppError> {
    let parse = |value: &str| {
        NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
            .map_err(|_| AppError::Validation("dates must be YYYY-MM-DD".into()))
    };
    let (start, end) = (parse(from)?, parse(to)?);
    if start > end {
        return Err(AppError::Validation(
            "start date must be on or before end date".into(),
        ));
    }
    if (end - start).num_days() > 366 {
        return Err(AppError::Validation("choose at most one year".into()));
    }
    Ok((
        start.format("%Y-%m-%d").to_string(),
        end.format("%Y-%m-%d").to_string(),
    ))
}

fn time_of(stamp: Option<&str>) -> String {
    stamp.and_then(|s| s.get(11..16)).unwrap_or("—").to_string()
}

pub fn night_pharmacy_report(db_path: &Path, input: DateRange) -> Result<PathBuf, AppError> {
    night_pharmacy_report_in(db_path, input, None)
}

pub(super) fn night_pharmacy_report_in(
    db_path: &Path,
    input: DateRange,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let (start, end) = range(&input.start_date, &input.end_date)?;
    let connection = db::open(db_path)?;
    let mut cycles = night_cycle_repo::list(&connection, &start, &end)?;
    cycles.reverse();
    let lines = night_cycle_repo::lines(&connection, None, &start, &end)?;

    let mut pdf = branded(
        db_path,
        "Bismi Complex - Night Pharmacy",
        "Night pharmacy cycles",
    )?;
    pdf.key_value("Period", &format!("{start} to {end}"));
    pdf.key_value("Cycles", &cycles.len().to_string());
    let sum = |f: fn(&crate::models::night_pharmacy::NightCycle) -> i64| {
        cycles.iter().map(f).sum::<i64>()
    };
    pdf.money_row("Restocked (at sale price)", sum(|c| c.total_restock_paise));
    pdf.money_row("Dispensed", sum(|c| c.total_dispensed_paise));
    pdf.money_row("Returned to main pharmacy", sum(|c| c.total_returned_paise));
    pdf.money_row("Discarded (expired)", sum(|c| c.total_discarded_paise));

    pdf.section("Cycles");
    let rows: Vec<Vec<String>> = cycles
        .iter()
        .map(|c| {
            vec![
                c.business_date.clone(),
                time_of(Some(&c.opened_at)),
                time_of(c.closed_at.as_deref()),
                format_pkr(c.total_restock_paise),
                format_pkr(c.total_dispensed_paise),
                format_pkr(c.total_returned_paise),
                format_pkr(c.total_discarded_paise),
                c.gap_qty.to_string(),
            ]
        })
        .collect();
    pdf.table(
        &[
            "Night of",
            "Opened",
            "Closed",
            "Restocked",
            "Dispensed",
            "Returned",
            "Discarded",
            "Gap",
        ],
        &rows,
        &[2.2, 1.3, 1.3, 2.0, 2.0, 2.0, 2.0, 1.0],
    );

    for cycle in &cycles {
        let items: Vec<&DiscrepancyLine> =
            lines.iter().filter(|l| l.cycle_id == cycle.id).collect();
        if items.is_empty() {
            continue;
        }
        pdf.section(&format!(
            "Night of {} ({})",
            cycle.business_date, cycle.status
        ));
        pdf.table(
            &[
                "Item",
                "Received",
                "Dispensed",
                "Returned",
                "Discarded",
                "On hand",
                "Gap",
            ],
            &item_rows(&items),
            &[4.0, 1.5, 1.5, 1.5, 1.5, 1.5, 1.0],
        );
    }

    pdf.section("Discrepancies");
    let gaps: Vec<&DiscrepancyLine> = lines.iter().filter(|l| l.gap != 0).collect();
    if gaps.is_empty() {
        pdf.note("No discrepancies: every unit received was dispensed, returned, discarded or is on hand.");
    } else {
        let rows: Vec<Vec<String>> = gaps
            .iter()
            .map(|l| {
                let mut row = vec![l.business_date.clone()];
                row.extend(item_rows(&[l]).remove(0));
                row
            })
            .collect();
        pdf.table(
            &[
                "Night of",
                "Item",
                "Received",
                "Dispensed",
                "Returned",
                "Discarded",
                "On hand",
                "Gap",
            ],
            &rows,
            &[2.0, 3.5, 1.4, 1.4, 1.4, 1.4, 1.4, 1.0],
        );
        pdf.note("Gap = received - dispensed - discarded - returned - on hand. Investigate every non-zero line.");
    }
    finish_in(pdf, "night_pharmacy", output_dir)
}

fn item_rows(lines: &[&DiscrepancyLine]) -> Vec<Vec<String>> {
    lines
        .iter()
        .map(|l| {
            vec![
                l.item_name.clone(),
                l.received.to_string(),
                l.dispensed.to_string(),
                l.returned.to_string(),
                l.discarded.to_string(),
                l.on_hand.to_string(),
                l.gap.to_string(),
            ]
        })
        .collect()
}
