//! Input checks: physical bounds and allowed words. Nothing here interprets a
//! value clinically; out-of-range readings are refused only when impossible.

use crate::errors::AppError;
use crate::models::gynec::{AncInput, DeliveryInput, UltrasoundInput};

pub const SCAN_TYPES: [&str; 9] = [
    "obstetric_early", "obstetric_dating", "obstetric_anomaly", "obstetric_growth", "obstetric_doppler",
    "pelvic", "transvaginal", "follicular_study", "other",
];
pub const DELIVERY_TYPES: [&str; 6] = ["svd", "assisted_vaginal", "c_section", "breech", "forceps", "vacuum"];
pub const OUTCOMES: [&str; 4] = ["live_birth", "stillbirth", "multiple_live", "multiple_mixed"];

pub fn is_obstetric(scan_type: &str) -> bool {
    scan_type.starts_with("obstetric_")
}

fn range<T: PartialOrd + Copy + std::fmt::Display>(value: Option<T>, low: T, high: T, field: &str) -> Result<(), AppError> {
    match value {
        Some(v) if v < low || v > high => {
            Err(AppError::Validation(format!("{field} must be between {low} and {high}")))
        }
        _ => Ok(()),
    }
}

fn one_of(value: Option<&str>, allowed: &[&str], field: &str) -> Result<(), AppError> {
    match value {
        Some(v) if !allowed.contains(&v) => Err(AppError::Validation(format!("{field} is not a known value"))),
        _ => Ok(()),
    }
}

pub fn clean(value: Option<String>) -> Option<String> {
    value.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}

pub fn anc(input: AncInput) -> Result<AncInput, AppError> {
    let v = AncInput {
        presentation: clean(input.presentation),
        edema: clean(input.edema),
        proteinuria: clean(input.proteinuria),
        fetal_movement: clean(input.fetal_movement),
        notes: clean(input.notes),
        ..input
    };
    range(v.fundal_height_cm, 5, 50, "Fundal height")?;
    range(v.fetal_heart_rate, 50, 240, "Fetal heart rate")?;
    range(v.weight_kg, 25.0, 250.0, "Weight")?;
    range(v.bp_systolic, 50, 260, "Systolic BP")?;
    range(v.bp_diastolic, 20, 180, "Diastolic BP")?;
    range(v.hemoglobin, 2.0, 25.0, "Hemoglobin")?;
    one_of(v.presentation.as_deref(), &["cephalic", "breech", "transverse", "variable"], "Presentation")?;
    one_of(v.edema.as_deref(), &["none", "mild", "moderate", "severe"], "Edema")?;
    one_of(v.proteinuria.as_deref(), &["nil", "trace", "1+", "2+", "3+"], "Proteinuria")?;
    one_of(v.fetal_movement.as_deref(), &["normal", "reduced", "absent"], "Fetal movement")?;
    if let (Some(s), Some(d)) = (v.bp_systolic, v.bp_diastolic) {
        if d >= s {
            return Err(AppError::Validation("Diastolic BP must be below systolic".into()));
        }
    }
    Ok(v)
}

pub fn ultrasound(input: UltrasoundInput) -> Result<UltrasoundInput, AppError> {
    let v = UltrasoundInput {
        scan_type: input.scan_type.trim().to_owned(),
        referral_reason: clean(input.referral_reason),
        placenta_position: clean(input.placenta_position),
        placenta_grade: clean(input.placenta_grade),
        fetal_presentation: clean(input.fetal_presentation),
        uterus_size: clean(input.uterus_size),
        ovaries_findings: clean(input.ovaries_findings),
        findings: clean(input.findings),
        impression: clean(input.impression),
        scan_date: clean(input.scan_date),
        ..input
    };
    if !SCAN_TYPES.contains(&v.scan_type.as_str()) {
        return Err(AppError::Validation("Choose a scan type".into()));
    }
    if is_obstetric(&v.scan_type) && v.pregnancy_id.is_none() {
        return Err(AppError::Domain {
            code: "PREGNANCY_REQUIRED",
            message: "An obstetric scan needs a pregnancy record".into(),
        });
    }
    range(v.gestational_age_weeks, 0, 45, "Gestational age (weeks)")?;
    range(v.gestational_age_days, 0, 6, "Gestational age (days)")?;
    range(v.bpd_mm, 5.0, 120.0, "BPD")?;
    range(v.hc_mm, 20.0, 400.0, "HC")?;
    range(v.ac_mm, 20.0, 450.0, "AC")?;
    range(v.fl_mm, 2.0, 90.0, "FL")?;
    range(v.efw_grams, 1, 7000, "EFW")?;
    range(v.afi_cm, 0.0, 50.0, "AFI")?;
    range(v.fetal_heart_rate, 50, 240, "Fetal heart rate")?;
    range(v.number_of_fetuses, 1, 6, "Number of fetuses")?;
    one_of(v.placenta_grade.as_deref(), &["0", "I", "II", "III"], "Placenta grade")?;
    Ok(v)
}

/// Signing needs the two summary fields.
pub fn ready_to_sign(v: &UltrasoundInput) -> Result<(), AppError> {
    if v.findings.is_none() || v.impression.is_none() {
        return Err(AppError::Domain {
            code: "ULTRASOUND_INCOMPLETE",
            message: "Findings and impression are required before signing".into(),
        });
    }
    Ok(())
}

pub fn delivery(input: DeliveryInput) -> Result<DeliveryInput, AppError> {
    let v = DeliveryInput {
        sex: clean(input.sex),
        complications: clean(input.complications),
        notes: clean(input.notes),
        delivery_date: clean(input.delivery_date),
        ..input
    };
    one_of(Some(v.delivery_type.as_str()), &DELIVERY_TYPES, "Delivery type")?;
    one_of(Some(v.outcome.as_str()), &OUTCOMES, "Outcome")?;
    one_of(v.sex.as_deref(), &["male", "female", "ambiguous"], "Sex")?;
    range(v.baby_weight_grams, 200, 7000, "Baby weight")?;
    range(v.apgar_1min, 0, 10, "Apgar at 1 min")?;
    range(v.apgar_5min, 0, 10, "Apgar at 5 min")?;
    range(v.blood_loss_ml, 0, 10000, "Blood loss")?;
    Ok(v)
}

pub fn obstetric_counts(gravida: i64, para: i64, abortions: i64, living: i64) -> Result<(), AppError> {
    range(Some(gravida), 1, 30, "Gravida")?;
    range(Some(para), 0, 30, "Para")?;
    range(Some(abortions), 0, 30, "Abortions")?;
    range(Some(living), 0, 30, "Living")?;
    if para + abortions > gravida {
        return Err(AppError::Validation("Para + abortions cannot exceed gravida".into()));
    }
    Ok(())
}
