//! What a prescription prints about this visit's vitals and ordered tests.
//! One wording for both engines (printpdf and the pdfme template).

use chrono::{Local, NaiveDateTime, TimeZone, Utc};
use rusqlite::Connection;

use crate::db::repositories::{opd_vitals_repo, settings_repo};
use crate::errors::AppError;
use crate::models::opd_vitals::VisitVitals;

fn enabled(connection: &Connection, key: &str) -> Result<bool, AppError> {
    Ok(settings_repo::get(connection, key)?.map(|value| value.trim() != "false").unwrap_or(true))
}

/// `72.0` → "72", `72.5` → "72.5".
fn number(value: f64) -> String {
    let text = format!("{value:.1}");
    text.strip_suffix(".0").map(str::to_owned).unwrap_or(text)
}

fn local_time(utc: &str) -> String {
    NaiveDateTime::parse_from_str(utc, "%Y-%m-%d %H:%M:%S")
        .map(|naive| Utc.from_utc_datetime(&naive).with_timezone(&Local).format("%-I:%M %p").to_string())
        .unwrap_or_else(|_| utc.to_owned())
}

/// "Vitals (10:32 AM) — BP 120/80 · Pulse 76 · …": only the readings taken.
pub fn vitals_line(vitals: &VisitVitals) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let (Some(sys), Some(dia)) = (vitals.bp_systolic, vitals.bp_diastolic) {
        parts.push(format!("BP {sys}/{dia}"));
    }
    if let Some(pulse) = vitals.pulse_bpm {
        parts.push(format!("Pulse {pulse}"));
    }
    if let Some(celsius) = vitals.temperature_c {
        parts.push(format!("Temp {}°F", number(celsius * 9.0 / 5.0 + 32.0)));
    }
    if let Some(spo2) = vitals.spo2 {
        parts.push(format!("SpO2 {spo2}%"));
    }
    if let Some(rate) = vitals.respiratory_rate {
        parts.push(format!("RR {rate}"));
    }
    if let Some(sugar) = vitals.blood_sugar_mgdl {
        parts.push(format!("BSR {sugar} mg/dL"));
    }
    if let Some(weight) = vitals.weight_kg {
        parts.push(format!("Wt {} kg", number(weight)));
    }
    if let Some(height) = vitals.height_cm {
        parts.push(format!("Ht {} cm", number(height)));
    }
    if parts.is_empty() {
        return None;
    }
    Some(format!("Vitals ({}) — {}", local_time(&vitals.recorded_at), parts.join(" · ")))
}

/// The newest reading on this visit, while `prescription.show_vitals` is on.
pub fn for_prescription(connection: &Connection, visit_id: i64) -> Result<Option<String>, AppError> {
    if !enabled(connection, "prescription.show_vitals")? {
        return Ok(None);
    }
    let newest = opd_vitals_repo::list_for_visit(connection, visit_id)?.into_iter().next();
    Ok(newest.as_ref().and_then(vitals_line))
}

/// Weight/height off the visit's newest vitals row, formatted like "72 kg" /
/// "170 cm" (same rounding as `vitals_line`). Unlike `for_prescription`, this
/// is never gated by `prescription.show_vitals` — the prescription header
/// shows these beside age/gender regardless of whether the vitals box is on.
pub fn weight_height(connection: &Connection, visit_id: i64) -> Result<(Option<String>, Option<String>), AppError> {
    let newest = opd_vitals_repo::list_for_visit(connection, visit_id)?.into_iter().next();
    let weight = newest.as_ref().and_then(|v| v.weight_kg).map(|kg| format!("{} kg", number(kg)));
    let height = newest.as_ref().and_then(|v| v.height_cm).map(|cm| format!("{} cm", number(cm)));
    Ok((weight, height))
}

/// Tests and profiles ordered on this visit, while `prescription.show_advised_tests` is on.
pub fn advised_tests(connection: &Connection, visit_id: i64) -> Result<Vec<String>, AppError> {
    if !enabled(connection, "prescription.show_advised_tests")? {
        return Ok(Vec::new());
    }
    opd_vitals_repo::advised_tests(connection, visit_id)
}
