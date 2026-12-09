//! The 80mm walk-in lab receipt: one model, drawn as a PDF (desk viewer,
//! phones, documents library) and as raw ESC/POS (desk thermal printer, lab
//! phone Bluetooth printer).

use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDateTime};
use rusqlite::Connection;

use super::turnaround::{format_reporting_time, LOCAL_FORMAT};
use crate::db::{
    self,
    repositories::{patient_repo, settings_repo, visit_repo, walkin_lab_repo},
};
use crate::errors::AppError;
use crate::models::payment::method_label;
use crate::models::walkin_lab::{ReceiptLine, WalkinLabReceipt};
use crate::services::branding_service;
use crate::services::reports::pdf::pdf_thermal;
use crate::services::reports::pdf::token_slip::display_date;
use crate::services::reports::thermal_style::ThermalStyle;

#[path = "receipt_print.rs"]
mod print;

pub use print::{build, escpos};

fn setting(connection: &Connection, key: &str) -> Result<Option<String>, AppError> {
    Ok(settings_repo::get(connection, key)?.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()))
}

pub fn model(connection: &Connection, visit_id: i64) -> Result<WalkinLabReceipt, AppError> {
    model_at(connection, visit_id, Local::now().naive_local())
}

/// `now` decides "Today" / "Tomorrow" on the slip; tests pin it.
pub fn model_at(connection: &Connection, visit_id: i64, now: NaiveDateTime) -> Result<WalkinLabReceipt, AppError> {
    let visit = visit_repo::find_summary(connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let charges = walkin_lab_repo::lab_charges(connection, visit_id)?;
    if charges.is_empty() {
        return Err(AppError::Domain {
            code: "LAB_ORDER_REQUIRED",
            message: "This visit has no lab tests to put on a receipt".into(),
        });
    }
    let patient = match visit.patient_id {
        Some(id) => patient_repo::find_by_id(connection, id)?,
        None => None,
    };
    let due = match walkin_lab_repo::report_due(connection, visit_id)? {
        Some(stored) => NaiveDateTime::parse_from_str(&stored, LOCAL_FORMAT)
            .map_err(|_| AppError::InvariantViolated(format!("bad report_due_at {stored}")))?,
        None => super::compute_reporting_time(connection, visit_id, now)?,
    };
    let methods = walkin_lab_repo::payment_methods(connection, visit_id)?;
    let total_paise: i64 = charges.iter().map(|c| c.amount_paise).sum();
    let paid_paise: i64 = charges.iter().map(|c| c.paid_paise).sum();
    // Date and time of registration (= payment), stored UTC, printed local.
    let printed_at = NaiveDateTime::parse_from_str(&visit.created_at, LOCAL_FORMAT)
        .map(|utc| utc.and_utc().with_timezone(&Local).naive_local())
        .unwrap_or(now);
    Ok(WalkinLabReceipt {
        visit_id,
        hospital_name: setting(connection, "hospital.name")?.unwrap_or_else(|| "Bismi Complex Hospital".into()),
        hospital_phone: setting(connection, "hospital.phone")?,
        date: display_date(&printed_at.format("%Y-%m-%d").to_string()),
        time: printed_at.format("%H:%M").to_string(),
        patient_name: visit.patient_name,
        cnic: patient.as_ref().and_then(|p| p.cnic.clone()).filter(|v| !v.trim().is_empty()),
        phone: patient.as_ref().and_then(|p| p.phone.clone()).filter(|v| !v.trim().is_empty()),
        items: charges
            .iter()
            .map(|c| ReceiptLine { description: short_description(&c.description), amount_paise: c.amount_paise })
            .collect(),
        total_paise,
        paid_paise,
        balance_paise: total_paise - paid_paise,
        payment_method: (!methods.is_empty())
            .then(|| methods.iter().map(|m| method_label(m)).collect::<Vec<_>>().join(" + ")),
        reporting_at: due.format(LOCAL_FORMAT).to_string(),
        reporting_time: format_reporting_time(due, now),
    })
}

/// "Iron Studies (Profile) · individual total Rs 2,300.00" → "Iron Studies (Profile)".
fn short_description(description: &str) -> String {
    description.split(" · ").next().unwrap_or(description).trim().to_owned()
}

pub fn data(db_path: &Path, visit_id: i64) -> Result<WalkinLabReceipt, AppError> {
    model(&db::open(db_path)?, visit_id)
}

/// Desktop host: writes the PDF under `prints/` and returns its path.
pub fn generate(db_path: &Path, visit_id: i64) -> Result<PathBuf, AppError> {
    let connection = db::open(db_path)?;
    let receipt = model(&connection, visit_id)?;
    let path = pdf_thermal::receipt_path(db_path, "walkin_lab", visit_id)?;
    build(&receipt).with_credit(branding_service::credit_in(&connection)?).save(&path)?;
    Ok(path)
}

/// PDF bytes for LAN clients and phones; no host path is exposed.
pub fn bytes(db_path: &Path, visit_id: i64) -> Result<Vec<u8>, AppError> {
    let connection = db::open(db_path)?;
    build(&model(&connection, visit_id)?).with_credit(branding_service::credit_in(&connection)?).into_bytes()
}

/// Raw ESC/POS for the desk printer and the lab phone's Bluetooth printer.
pub fn escpos_for(db_path: &Path, visit_id: i64) -> Result<Vec<u8>, AppError> {
    let connection = db::open(db_path)?;
    let style = ThermalStyle::from_connection(&connection)?;
    let credit = branding_service::credit_in(&connection)?;
    Ok(escpos(&model(&connection, visit_id)?, style, credit.as_deref()))
}
