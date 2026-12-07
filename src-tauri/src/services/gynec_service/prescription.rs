//! The obstetric lines a prescription prints when its patient has an active
//! pregnancy: G/P code and gestation, flagged drugs, next ANC, ultrasound advised.
//! Printed for any prescriber, since the warning protects the patient.

use rusqlite::Connection;
use serde::Serialize;

use super::{dates, drugs, to_pregnancy};
use crate::db::repositories::{gynec_repo, ultrasound_repo};
use crate::errors::AppError;

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionObstetrics {
    /// "G2 P1 A0 L1".
    pub obstetric_code: String,
    /// "14w 2d".
    pub gestation: Option<String>,
    pub edd: Option<String>,
    pub pregnancy_cautions: Vec<String>,
    pub next_anc_on: Option<String>,
    pub ultrasound_advised: Option<String>,
}

pub fn scan_label(scan_type: &str) -> String {
    match scan_type {
        "obstetric_early" => "Early pregnancy scan",
        "obstetric_dating" => "Dating scan",
        "obstetric_anomaly" => "Anomaly scan",
        "obstetric_growth" => "Growth scan",
        "obstetric_doppler" => "Doppler scan",
        "pelvic" => "Pelvic ultrasound",
        "transvaginal" => "Transvaginal ultrasound",
        "follicular_study" => "Follicular study",
        _ => "Ultrasound",
    }
    .to_owned()
}

/// `None` when the patient has no active pregnancy.
pub fn for_prescription(
    conn: &Connection,
    patient_id: Option<i64>,
    visit_id: i64,
    medicines: &[String],
    follow_up_on: Option<&str>,
) -> Result<Option<PrescriptionObstetrics>, AppError> {
    let Some(patient_id) = patient_id else { return Ok(None) };
    let Some(row) = gynec_repo::active_pregnancy(conn, patient_id)? else { return Ok(None) };
    let pregnancy_id = row.id;
    let pregnancy = to_pregnancy(row)?;
    let weeks = pregnancy.gestation.as_ref().map(|g| g.weeks);
    let list = gynec_repo::active_drugs(conn)?;
    let pregnancy_cautions = medicines
        .iter()
        .filter_map(|name| drugs::caution_line(&drugs::check(&list, name, weeks)))
        .collect();
    let scans: Vec<String> = ultrasound_repo::for_visit(conn, visit_id)?
        .into_iter()
        .map(|report| scan_label(&report.values.scan_type))
        .collect();
    let advised_in_anc = gynec_repo::anc_for_visit(conn, pregnancy_id, visit_id)?
        .is_some_and(|anc| anc.values.ultrasound_advised);
    let ultrasound_advised = if !scans.is_empty() {
        Some(scans.join(", "))
    } else if advised_in_anc {
        Some("Ultrasound".to_owned())
    } else {
        None
    };
    Ok(Some(PrescriptionObstetrics {
        obstetric_code: pregnancy.obstetric_code,
        gestation: pregnancy.gestation.as_ref().map(dates::label),
        edd: pregnancy.gestation.as_ref().map(|g| g.effective_edd.clone()),
        pregnancy_cautions,
        next_anc_on: follow_up_on.map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned),
        ultrasound_advised,
    }))
}
