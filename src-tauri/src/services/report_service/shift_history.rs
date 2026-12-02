//! Shift History (A4): every shift in a period with its times, worked hours,
//! pauses and lateness, plus a per-staff summary. Money-free; the day book is
//! untouched (it reads payments, never shift sessions).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDateTime, TimeZone, Utc};

use crate::errors::AppError;
use crate::models::shift::{ShiftWorkQuery, ShiftWorkRow};
use crate::models::user::SessionUser;
use crate::services::shift_service;

use super::{branded, finish_in};

pub fn shift_history_report(
    db_path: &Path,
    query: ShiftWorkQuery,
    actor: &SessionUser,
) -> Result<PathBuf, AppError> {
    let (from, to) = (query.from.clone(), query.to.clone());
    let rows = shift_service::list_work(db_path, query, actor)?;
    let mut pdf = branded(db_path, "Bismi Complex - Shift History", "Shift history")?;
    pdf.key_value("Period", &format!("{from} to {to}"));
    pdf.key_value("Shifts", &rows.len().to_string());
    pdf.key_value("Worked", &hours(rows.iter().map(|r| r.worked_minutes).sum()));
    let late: Vec<&ShiftWorkRow> = rows.iter().filter(|r| r.late_minutes > 0).collect();
    pdf.key_value(
        "Late openings",
        &format!("{} ({} min in total)", late.len(), late.iter().map(|r| r.late_minutes).sum::<i64>()),
    );

    pdf.section("By staff member");
    let mut people: BTreeMap<String, (i64, i64, i64, i64)> = BTreeMap::new();
    for row in &rows {
        let entry = people.entry(name(row)).or_default();
        entry.0 += 1;
        entry.1 += row.worked_minutes;
        entry.2 += row.pause_count;
        entry.3 += row.late_minutes;
    }
    let summary: Vec<Vec<String>> = people
        .into_iter()
        .map(|(who, (count, worked, pauses, late))| {
            vec![who, count.to_string(), hours(worked), pauses.to_string(), format!("{late} min")]
        })
        .collect();
    pdf.table(&["Staff", "Shifts", "Worked", "Pauses", "Late"], &summary, &[4.0, 1.5, 2.0, 1.5, 2.0]);

    pdf.section("Shifts");
    let detail: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            vec![
                row.business_date.clone(),
                name(row),
                row.shift_type.clone(),
                clock(&row.opened_at),
                row.closed_at.as_deref().map(clock).unwrap_or_else(|| "open".into()),
                hours(row.worked_minutes),
                row.pause_count.to_string(),
                if row.late_minutes > 0 { format!("{} min", row.late_minutes) } else { "-".into() },
                row.status.clone(),
            ]
        })
        .collect();
    pdf.table(
        &["Date", "Staff", "Shift", "Opened", "Closed", "Worked", "Pauses", "Late", "Status"],
        &detail,
        &[2.0, 3.0, 1.6, 1.4, 1.4, 1.4, 1.2, 1.4, 1.8],
    );
    finish_in(pdf, "shift_history", None)
}

fn name(row: &ShiftWorkRow) -> String {
    row.full_name
        .clone()
        .or_else(|| row.username.clone())
        .unwrap_or_else(|| "Unknown".into())
}

pub(super) fn hours(minutes: i64) -> String {
    format!("{}h {:02}m", minutes / 60, minutes % 60)
}

/// SQLite stamps are UTC; staff read local wall-clock time.
fn clock(stamp: &str) -> String {
    NaiveDateTime::parse_from_str(stamp, "%Y-%m-%d %H:%M:%S")
        .map(|utc| Utc.from_utc_datetime(&utc).with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_else(|_| stamp.to_owned())
}
