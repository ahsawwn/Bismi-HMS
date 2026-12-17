//! Data for the A4 prescription template. No prices: a prescription is a
//! clinical document that doctors may also open.

use std::path::Path;

use rusqlite::Connection;
use serde::Serialize;

use crate::db::{
    self,
    repositories::{consultation_repo, doctor_repo, patient_repo, prescription_repo, settings_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::user::SessionUser;
use crate::services::doctor_scope;
use crate::services::document_verification;
use crate::services::opd_vitals_service::print as opd_vitals_print;
use crate::services::gynec_service::prescription::{for_prescription, PrescriptionObstetrics};

#[cfg(test)]
#[path = "prescription_print_tests.rs"]
mod tests;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionPrintItem {
    pub medicine_name: String,
    pub generic_name: Option<String>,
    pub dosage: Option<String>,
    pub frequency: Option<String>,
    pub duration: Option<String>,
    /// The doctor's own free-text note on this line, as typed.
    pub notes: Option<String>,
    /// What the catalogue drug is for, e.g. "Fever / pain". `None` for a
    /// free-typed item or a catalogue drug with no `indication` (066).
    pub indication: Option<String>,
    /// The catalogue's suggested instructions (`default_instructions`, 056) —
    /// distinct from `notes`, which is the doctor's own text for this line.
    pub instructions: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionPrint {
    pub prescription_id: i64,
    pub visit_id: i64,
    pub hospital_name: String,
    pub created_at: String,
    pub patient_name: String,
    pub age: Option<String>,
    pub gender: Option<String>,
    pub cnic: Option<String>,
    pub phone: Option<String>,
    pub doctor_name: Option<String>,
    pub doctor_specialty: Option<String>,
    pub doctor_pmdc: Option<String>,
    pub complaints: Option<String>,
    pub diagnosis: Option<String>,
    pub advice: Option<String>,
    pub follow_up_on: Option<String>,
    /// This visit's newest vitals as one line; `None` hides the box.
    pub vitals_line: Option<String>,
    /// Off the same vitals row as `vitals_line`, but never gated by
    /// `prescription.show_vitals` — e.g. "72 kg" / "170 cm".
    pub weight_kg: Option<String>,
    pub height_cm: Option<String>,
    /// `"opd"`, `"ipd"`, `"walkin_lab"` or `"home_visit"` (`visits.visit_type`).
    pub visit_type: Option<String>,
    /// `patients.allergies`, shown prominently (never defaults to "None").
    pub allergies: Option<String>,
    /// Warning signs to return for, from this visit's consultation (066).
    pub red_flags: Option<String>,
    /// `prescription.default_red_flag_text` — shown when `red_flags` is unset.
    pub default_red_flag_text: String,
    /// `prescription.valid_days` — how long the prescription is valid for.
    pub valid_days: i64,
    /// Anti-forgery verification QR (`document_verification::qr`), scoped to
    /// this visit id. `None` only if the QR could not be built.
    pub qr_data_uri: Option<String>,
    /// Single tests by name, profiles as "{name} (Profile)".
    pub investigations: Vec<String>,
    pub items: Vec<PrescriptionPrintItem>,
    /// Present only while the patient has an active pregnancy.
    pub obstetrics: Option<PrescriptionObstetrics>,
}

fn blank_to_none(value: Option<String>) -> Option<String> {
    value.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}

fn duration(days: Option<i64>) -> Option<String> {
    match days? {
        1 => Some("1 day".into()),
        days => Some(format!("{days} days")),
    }
}

/// `prescription.show_drug_purpose` (migration 067): off by default, pending medical-director
/// review of the seeded `indication`/`default_instructions` text (migration 066, 061's catalogue
/// import). Opposite default from `opd_vitals_service::print::enabled`'s helper, which is why
/// this is its own small check rather than a shared one.
fn show_drug_purpose(connection: &Connection) -> Result<bool, AppError> {
    Ok(settings_repo::get(connection, "prescription.show_drug_purpose")?
        .map(|value| value.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false))
}

/// The newest prescription on the visit, which is the one the doctor just wrote.
fn model(connection: &Connection, visit_id: i64) -> Result<PrescriptionPrint, AppError> {
    let visit = visit_repo::find_summary(connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let detail = prescription_repo::list_for_visit(connection, visit_id)?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::Domain {
            code: "PRESCRIPTION_REQUIRED",
            message: "This visit has no prescription to print".into(),
        })?;
    let patient = match visit.patient_id {
        Some(id) => patient_repo::find_by_id(connection, id)?,
        None => None,
    };
    let doctor = match detail.prescription.doctor_id.or(visit.doctor_id) {
        Some(id) => doctor_repo::find_by_id(connection, id)?,
        None => None,
    };
    // Both follow Settings (`prescription.show_vitals` / `show_advised_tests`).
    let investigations = opd_vitals_print::advised_tests(connection, visit_id)?;
    let vitals_line = opd_vitals_print::for_prescription(connection, visit_id)?;
    let (weight_kg, height_cm) = opd_vitals_print::weight_height(connection, visit_id)?;
    let show_drug_purpose = show_drug_purpose(connection)?;
    let mut items = Vec::with_capacity(detail.items.len());
    for item in detail.items {
        let (indication, instructions) = match item.drug_id {
            Some(drug_id) if show_drug_purpose => prescription_repo::catalog_notes(connection, drug_id)?,
            _ => (None, None),
        };
        items.push(PrescriptionPrintItem {
            generic_name: prescription_repo::generic_name(connection, &item.medicine_name)?,
            medicine_name: item.medicine_name,
            dosage: blank_to_none(item.dosage),
            frequency: blank_to_none(item.frequency),
            duration: duration(item.duration_days),
            notes: blank_to_none(item.instructions),
            indication: blank_to_none(indication),
            instructions: blank_to_none(instructions),
        });
    }
    let hospital = settings_repo::get(connection, "hospital.name")?.unwrap_or_default();
    let age = visit.patient_age.or(patient.as_ref().and_then(|value| value.age_years));
    let p = detail.prescription;
    let names: Vec<String> = items.iter().map(|item| item.medicine_name.clone()).collect();
    let obstetrics = for_prescription(connection, visit.patient_id, visit_id, &names, p.follow_up_on.as_deref())?;
    // `red_flags` lives on the visit's consultation row, not the prescription.
    let red_flags = consultation_repo::find_by_visit(connection, visit_id)?
        .and_then(|consultation| blank_to_none(consultation.red_flags));
    let default_red_flag_text =
        settings_repo::get(connection, "prescription.default_red_flag_text")?.unwrap_or_default();
    let valid_days = settings_repo::get(connection, "prescription.valid_days")?
        .and_then(|value| value.trim().parse::<i64>().ok())
        .unwrap_or(30);
    let qr_data_uri = document_verification::qr("BISMI-RX", visit_id).ok();
    Ok(PrescriptionPrint {
        prescription_id: p.id,
        visit_id,
        hospital_name: if hospital.trim().is_empty() { "Bismi Complex Hospital".into() } else { hospital },
        created_at: p.created_at,
        patient_name: visit.patient_name,
        age: age.map(|years| format!("{years} Y")),
        gender: blank_to_none(visit.patient_gender.or(patient.as_ref().and_then(|v| v.gender.clone()))),
        cnic: blank_to_none(patient.as_ref().and_then(|value| value.cnic.clone())),
        phone: blank_to_none(patient.as_ref().and_then(|v| v.phone.clone()).or(visit.patient_phone)),
        doctor_name: p.doctor_name.or_else(|| doctor.as_ref().map(|value| value.name.clone())),
        doctor_specialty: blank_to_none(doctor.as_ref().and_then(|value| value.specialty.clone())),
        doctor_pmdc: blank_to_none(doctor.and_then(|value| value.pmdc_number)),
        complaints: blank_to_none(p.complaints),
        diagnosis: blank_to_none(p.diagnosis),
        advice: blank_to_none(p.advice),
        follow_up_on: blank_to_none(p.follow_up_on),
        vitals_line,
        weight_kg,
        height_cm,
        visit_type: blank_to_none(Some(visit.visit_type)),
        allergies: blank_to_none(patient.as_ref().and_then(|value| value.allergies.clone())),
        red_flags,
        default_red_flag_text,
        valid_days,
        qr_data_uri,
        investigations,
        items,
        obstetrics,
    })
}

pub fn data(db_path: &Path, actor: &SessionUser, visit_id: i64) -> Result<PrescriptionPrint, AppError> {
    let connection = db::open(db_path)?;
    doctor_scope::ensure_visit_access(&connection, actor, visit_id)?;
    model(&connection, visit_id)
}
