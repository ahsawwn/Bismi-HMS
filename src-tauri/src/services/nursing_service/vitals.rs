//! Vitals validation. Values outside these bounds cannot be real readings and
//! are refused; the phone warns earlier, at clinical (not physical) limits.

use crate::errors::AppError;
use crate::models::nursing::VitalsInput;

fn range_f(value: Option<f64>, label: &str, min: f64, max: f64) -> Result<(), AppError> {
    match value {
        Some(v) if !v.is_finite() || v < min || v > max => Err(AppError::Validation(format!(
            "{label} must be between {min} and {max}"
        ))),
        _ => Ok(()),
    }
}

fn range_i(value: Option<i64>, label: &str, min: i64, max: i64) -> Result<(), AppError> {
    match value {
        Some(v) if v < min || v > max => Err(AppError::Validation(format!(
            "{label} must be between {min} and {max}"
        ))),
        _ => Ok(()),
    }
}

pub fn clean(mut input: VitalsInput) -> Result<VitalsInput, AppError> {
    input.notes = input
        .notes
        .map(|notes| notes.trim().to_owned())
        .filter(|notes| !notes.is_empty());
    let measured = input.temperature_c.is_some()
        || input.pulse_bpm.is_some()
        || input.bp_systolic.is_some()
        || input.bp_diastolic.is_some()
        || input.spo2.is_some()
        || input.respiratory_rate.is_some()
        || input.blood_sugar_mgdl.is_some()
        || input.weight_kg.is_some()
        || input.height_cm.is_some()
        || input.pain_score.is_some();
    if !measured {
        return Err(AppError::Domain {
            code: "VITALS_REQUIRED",
            message: "Enter at least one reading".into(),
        });
    }
    range_f(input.temperature_c, "Temperature (°C)", 25.0, 45.0)?;
    range_i(input.pulse_bpm, "Pulse", 20, 250)?;
    range_i(input.bp_systolic, "Systolic BP", 40, 300)?;
    range_i(input.bp_diastolic, "Diastolic BP", 20, 200)?;
    if input.bp_systolic.is_some() != input.bp_diastolic.is_some() {
        return Err(AppError::Validation("Enter both systolic and diastolic BP".into()));
    }
    if let (Some(sys), Some(dia)) = (input.bp_systolic, input.bp_diastolic) {
        if sys <= dia {
            return Err(AppError::Validation("Systolic BP must be above diastolic".into()));
        }
    }
    range_i(input.spo2, "SpO₂", 50, 100)?;
    range_i(input.respiratory_rate, "Respiratory rate", 4, 80)?;
    range_i(input.blood_sugar_mgdl, "Blood sugar", 10, 1000)?;
    range_f(input.weight_kg, "Weight (kg)", 0.3, 400.0)?;
    range_f(input.height_cm, "Height (cm)", 20.0, 250.0)?;
    range_i(input.pain_score, "Pain score", 0, 10)?;
    if input.notes.as_ref().is_some_and(|notes| notes.chars().count() > 500) {
        return Err(AppError::Validation("Notes must be at most 500 characters".into()));
    }
    Ok(input)
}
