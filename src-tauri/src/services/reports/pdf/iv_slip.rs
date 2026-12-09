//! 80mm IV medication slip. The patient carries it from the doctor to the
//! pharmacy, so it holds no prices; the code on it matches the visit.

use std::path::{Path, PathBuf};

use rand::Rng;
use rusqlite::Connection;
use serde::Serialize;

use crate::db::{
    self,
    repositories::{iv_repo, patient_repo, settings_repo, token_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::iv::IvRecording;
use crate::models::user::SessionUser;
use crate::services::doctor_scope;
use crate::services::reports::pdf::token_slip::{display_date, display_time};

#[path = "iv_slip_print.rs"]
mod print;
#[cfg(test)]
#[path = "iv_slip_tests.rs"]
mod tests;

pub use print::{build, escpos};

/// No 0/O or 1/I/L: the pharmacist reads the code off thermal paper.
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
const CODE_LENGTH: usize = 6;

/// One IV order, taken apart the way the consult screens put it together:
/// `fluid + additive + …`, volume in dosage, `rate over duration` in frequency.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IvSlipItem {
    pub fluid: String,
    pub volume: Option<String>,
    pub rate: Option<String>,
    pub duration: Option<String>,
    pub additives: Vec<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IvSlip {
    pub visit_id: i64,
    pub hospital_name: String,
    pub token_label: Option<String>,
    pub date: String,
    pub time: String,
    pub patient_name: String,
    pub cnic: Option<String>,
    pub doctor_name: String,
    pub items: Vec<IvSlipItem>,
    pub verification_code: String,
}

pub fn parse_item(order: &IvRecording) -> IvSlipItem {
    let mut parts = order.medicine_name.split(" + ").map(str::trim);
    let fluid = parts.next().unwrap_or_default().to_owned();
    let additives = parts.filter(|part| !part.is_empty()).map(str::to_owned).collect();
    let (rate, duration) = match order.frequency.as_deref().map(str::trim) {
        Some(text) if text.starts_with("over ") => (None, Some(text[5..].trim().to_owned())),
        Some(text) => match text.split_once(" over ") {
            Some((rate, duration)) => (Some(rate.trim().to_owned()), Some(duration.trim().to_owned())),
            None => (Some(text.to_owned()), None),
        },
        None => (None, None),
    };
    IvSlipItem { fluid, volume: order.dosage.clone(), rate, duration, additives, notes: order.reason.clone() }
}

/// The visit's code, issued on first use and kept for good.
fn slip_code(connection: &Connection, visit_id: i64) -> Result<String, AppError> {
    for _ in 0..8 {
        if let Some(code) = iv_repo::slip_code(connection, visit_id)? {
            return Ok(code);
        }
        let mut rng = rand::thread_rng();
        let code: String = (0..CODE_LENGTH)
            .map(|_| CODE_ALPHABET[rng.gen_range(0..CODE_ALPHABET.len())] as char)
            .collect();
        iv_repo::claim_slip_code(connection, visit_id, &code)?;
    }
    Err(AppError::InvariantViolated("could not issue an IV slip code".into()))
}

fn model(connection: &Connection, visit_id: i64) -> Result<IvSlip, AppError> {
    let visit = visit_repo::find_summary(connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let orders = iv_repo::find_by_visit(connection, visit_id)?;
    let Some(latest) = orders.iter().max_by(|a, b| a.created_at.cmp(&b.created_at)) else {
        return Err(AppError::Domain {
            code: "IV_ORDER_REQUIRED",
            message: "This visit has no IV order to print".into(),
        });
    };
    let token = token_repo::find_by_visit(connection, visit_id)?;
    let cnic = match visit.patient_id {
        Some(id) => patient_repo::find_by_id(connection, id)?.and_then(|patient| patient.cnic),
        None => None,
    };
    let hospital = settings_repo::get(connection, "hospital.name")?.unwrap_or_default();
    let stamp = format!("{}Z", latest.created_at.replace(' ', "T"));
    Ok(IvSlip {
        visit_id,
        hospital_name: if hospital.trim().is_empty() { "Bismi Complex Hospital".into() } else { hospital },
        token_label: token.map(|token| token.token_label),
        date: display_date(&visit.created_at.chars().take(10).collect::<String>()),
        time: display_time(Some(&stamp)),
        patient_name: visit.patient_name,
        cnic: cnic.filter(|value| !value.trim().is_empty()),
        doctor_name: latest.doctor_name.clone(),
        items: orders.iter().map(parse_item).collect(),
        verification_code: slip_code(connection, visit_id)?,
    })
}

/// Slip contents for the pdfme template and the desk screen.
pub fn data(db_path: &Path, actor: &SessionUser, visit_id: i64) -> Result<IvSlip, AppError> {
    let connection = db::open(db_path)?;
    doctor_scope::ensure_visit_access(&connection, actor, visit_id)?;
    model(&connection, visit_id)
}

pub fn generate(db_path: &Path, visit_id: i64) -> Result<PathBuf, AppError> {
    let slip = model(&db::open(db_path)?, visit_id)?;
    let path = super::pdf_thermal::receipt_path(db_path, "iv_slip", visit_id)?;
    build(&slip).with_credit(crate::services::branding_service::credit(db_path)?).save(&path)?;
    Ok(path)
}

/// Bytes for authenticated LAN clients; no server-local path is exposed.
pub fn bytes(db_path: &Path, visit_id: i64) -> Result<Vec<u8>, AppError> {
    let connection = db::open(db_path)?;
    build(&model(&connection, visit_id)?).with_credit(crate::services::branding_service::credit_in(&connection)?).into_bytes()
}

pub fn escpos_for(db_path: &Path, visit_id: i64) -> Result<Vec<u8>, AppError> {
    let connection = db::open(db_path)?;
    let style = crate::services::reports::thermal_style::ThermalStyle::from_connection(&connection)?;
    Ok(escpos(&model(&connection, visit_id)?, style))
}
