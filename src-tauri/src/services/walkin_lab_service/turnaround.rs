//! Reporting time: the whole order is ready when its slowest test is, plus a
//! buffer, rounded up to the next quarter hour.

use chrono::{Datelike, Duration, NaiveDateTime, Timelike};
use rusqlite::Connection;

use crate::db::repositories::{settings_repo, walkin_lab_repo};
use crate::errors::AppError;
use crate::models::walkin_lab::TurnaroundSettings;

/// Settings keys in the order of `CATEGORIES` plus default and buffer.
pub const CATEGORIES: [&str; 6] = ["hematology", "biochemistry", "serology", "microbiology", "pathology", "urine"];
const DEFAULTS: TurnaroundSettings = TurnaroundSettings {
    hematology_hours: 2,
    biochemistry_hours: 4,
    serology_hours: 24,
    microbiology_hours: 48,
    pathology_hours: 24,
    urine_hours: 4,
    default_hours: 24,
    buffer_percent: 10,
};
pub const LOCAL_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

/// Same loose match as the catalogue tabs (`canonicalCategory` in lab-catalog.ts).
pub fn category_key(raw: Option<&str>) -> Option<&'static str> {
    let value = raw?.trim().to_lowercase();
    if value.starts_with("urin") {
        return Some("urine");
    }
    if value.starts_with("haem") || value.starts_with("hem") {
        return Some("hematology");
    }
    CATEGORIES.iter().copied().find(|category| *category == value)
}

fn read(connection: &Connection, key: &str, fallback: i64) -> Result<i64, AppError> {
    Ok(settings_repo::get(connection, &format!("lab.turnaround.{key}"))?
        .and_then(|value| value.trim().parse::<i64>().ok())
        .filter(|value| *value >= 0)
        .unwrap_or(fallback))
}

pub fn settings(connection: &Connection) -> Result<TurnaroundSettings, AppError> {
    Ok(TurnaroundSettings {
        hematology_hours: read(connection, "hematology_hours", DEFAULTS.hematology_hours)?,
        biochemistry_hours: read(connection, "biochemistry_hours", DEFAULTS.biochemistry_hours)?,
        serology_hours: read(connection, "serology_hours", DEFAULTS.serology_hours)?,
        microbiology_hours: read(connection, "microbiology_hours", DEFAULTS.microbiology_hours)?,
        pathology_hours: read(connection, "pathology_hours", DEFAULTS.pathology_hours)?,
        urine_hours: read(connection, "urine_hours", DEFAULTS.urine_hours)?,
        default_hours: read(connection, "default_hours", DEFAULTS.default_hours)?,
        buffer_percent: read(connection, "buffer_percent", DEFAULTS.buffer_percent)?,
    })
}

pub fn save_settings(connection: &Connection, input: &TurnaroundSettings) -> Result<(), AppError> {
    let hours = [
        ("hematology_hours", input.hematology_hours),
        ("biochemistry_hours", input.biochemistry_hours),
        ("serology_hours", input.serology_hours),
        ("microbiology_hours", input.microbiology_hours),
        ("pathology_hours", input.pathology_hours),
        ("urine_hours", input.urine_hours),
        ("default_hours", input.default_hours),
    ];
    for (key, value) in hours {
        if !(1..=720).contains(&value) {
            return Err(AppError::Validation("turnaround hours must be between 1 and 720".into()));
        }
        settings_repo::set(connection, &format!("lab.turnaround.{key}"), &value.to_string())?;
    }
    if !(0..=100).contains(&input.buffer_percent) {
        return Err(AppError::Validation("buffer must be between 0 and 100 percent".into()));
    }
    settings_repo::set(connection, "lab.turnaround.buffer_percent", &input.buffer_percent.to_string())
}

fn category_hours(settings: &TurnaroundSettings, key: Option<&str>) -> i64 {
    match key {
        Some("hematology") => settings.hematology_hours,
        Some("biochemistry") => settings.biochemistry_hours,
        Some("serology") => settings.serology_hours,
        Some("microbiology") => settings.microbiology_hours,
        Some("pathology") => settings.pathology_hours,
        Some("urine") => settings.urine_hours,
        _ => settings.default_hours,
    }
}

/// Slowest test's hours: its own `turnaround_hours`, else its category's,
/// else the default. No tests at all ⇒ the default.
pub fn slowest_hours(rows: &[walkin_lab_repo::TurnaroundRow], settings: &TurnaroundSettings) -> i64 {
    rows.iter()
        .map(|row| {
            row.turnaround_hours
                .filter(|hours| *hours > 0)
                .unwrap_or_else(|| category_hours(settings, category_key(row.category.as_deref())))
        })
        .max()
        .unwrap_or(settings.default_hours)
}

/// `from + hours × (1 + buffer/100)`, rounded up to the next 15 minutes.
pub fn due_after(from: NaiveDateTime, hours: i64, buffer_percent: i64) -> NaiveDateTime {
    let minutes = (hours * 60 * (100 + buffer_percent) + 99) / 100;
    let raw = from.with_second(0).and_then(|t| t.with_nanosecond(0)).unwrap_or(from)
        + Duration::minutes(minutes);
    let over = i64::from(raw.minute() % 15);
    let carried = from.second() > 0 || from.nanosecond() > 0;
    if over == 0 && !carried {
        raw
    } else {
        raw + Duration::minutes(15 - over)
    }
}

/// When the visit's lab results will be ready, counted from `paid_at`.
pub fn compute_reporting_time(
    connection: &Connection,
    visit_id: i64,
    paid_at: NaiveDateTime,
) -> Result<NaiveDateTime, AppError> {
    let settings = settings(connection)?;
    let rows = walkin_lab_repo::turnaround_rows(connection, visit_id)?;
    Ok(due_after(paid_at, slowest_hours(&rows, &settings), settings.buffer_percent))
}

/// "Today, 3:30 PM" · "Tomorrow, 11:00 AM" · "Wed 11-Dec, 2:00 PM" (within a
/// week) · "18-Dec-2026" beyond that.
pub fn format_reporting_time(due: NaiveDateTime, now: NaiveDateTime) -> String {
    let days = (due.date() - now.date()).num_days();
    let clock = due.format("%-I:%M %p").to_string();
    match days {
        ..=0 => format!("Today, {clock}"),
        1 => format!("Tomorrow, {clock}"),
        2..=6 => format!("{} {}, {clock}", due.weekday(), due.format("%d-%b")),
        _ => due.format("%d-%b-%Y").to_string(),
    }
}
