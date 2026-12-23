use std::collections::HashMap;
use std::path::Path;

use rusqlite::Connection;

use crate::db::{self, repositories::settings_repo};
use crate::errors::AppError;
use crate::models::home_visit::HomeVisitDefaults;
use crate::models::opd_vitals::OpdVitalsRequirement;
use crate::models::printer::ROUTING_KINDS;
use crate::models::settings::{normalize_invoice_format, PrintPreferences, VitalsThresholds};

pub fn all(db_path: &Path) -> Result<Vec<(String, String)>, AppError> {
    settings_repo::all(&db::open(db_path)?)
}

/// Exact Windows/CUPS printer name selected in Settings. Blank means default.
pub fn thermal_printer_name(db_path: &Path) -> Result<Option<String>, AppError> {
    let connection = db::open(db_path)?;
    Ok(
        settings_repo::get(&connection, "print.thermal_printer_name")?
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty()),
    )
}

/// Exact Windows/CUPS A4 printer name selected in Settings. Blank means "use
/// whatever Windows' own default printer currently is" (the legacy behaviour).
pub fn desk_printer_name(db_path: &Path) -> Result<Option<String>, AppError> {
    let connection = db::open(db_path)?;
    Ok(
        settings_repo::get(&connection, "print.desk_printer_name")?
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty()),
    )
}

/// `print.routing`: a JSON object mapping a document kind (see
/// `models::printer::ROUTING_KINDS`) to `"thermal" | "desk" | "none"`.
/// Missing/unparsable keys fall back to each kind's own default so a
/// half-configured install still prints exactly as it did before this
/// setting existed.
pub fn print_routing(db_path: &Path) -> Result<HashMap<String, String>, AppError> {
    let connection = db::open(db_path)?;
    let stored: HashMap<String, String> = settings_repo::get(&connection, "print.routing")?
        .and_then(|value| serde_json::from_str(&value).ok())
        .unwrap_or_default();
    let mut routing = HashMap::new();
    for row in ROUTING_KINDS {
        let value = stored
            .get(row.kind)
            .filter(|value| row.allowed.contains(&value.as_str()))
            .cloned()
            .unwrap_or_else(|| row.default.to_owned());
        routing.insert(row.kind.to_owned(), value);
    }
    Ok(routing)
}

/// The resolved target for one document kind, defaulting when unset/invalid.
pub fn routing_for(db_path: &Path, kind: &str) -> Result<String, AppError> {
    let routing = print_routing(db_path)?;
    Ok(routing
        .get(kind)
        .cloned()
        .unwrap_or_else(|| {
            crate::models::printer::routing_kind(kind)
                .map(|row| row.default.to_owned())
                .unwrap_or_else(|| "none".to_owned())
        }))
}

/// Safe subset of settings needed by the front desk; no paths, ports or money.
pub fn print_preferences(db_path: &Path) -> Result<PrintPreferences, AppError> {
    let connection = db::open(db_path)?;
    let flag = |key: &str, fallback: bool| -> Result<bool, AppError> {
        Ok(settings_repo::get(&connection, key)?
            .as_deref()
            .map(|value| value.eq_ignore_ascii_case("true"))
            .unwrap_or(fallback))
    };
    let text = |key: &str| -> Result<String, AppError> {
        Ok(settings_repo::get(&connection, key)?.unwrap_or_default())
    };
    Ok(PrintPreferences {
        auto_token_slip: flag("print.auto_token_slip", true)?,
        auto_invoice_receipt: flag("print.auto_invoice_receipt", false)?,
        display_show_full_name: flag("queue.display_show_full_name", false)?,
        invoice_format: normalize_invoice_format(
            settings_repo::get(&connection, "print.invoice_format")?.as_deref(),
        ),
        pathologist_name: text("lab.pathologist_name")?,
        pathologist_pmdc: text("lab.pathologist_pmdc")?,
        show_prior_results: flag("lab.show_prior_results", true)?,
        prior_results_count: prior_results_count(&connection)?,
        accreditation_text: text("lab.accreditation_text")?,
        report_footer_extra: text("lab.report_footer_extra")?,
    })
}

/// Informational abnormal-vitals bands for the doctor's phone (never a
/// blocking rule). Each is read with its own fallback so a half-configured
/// install still gets sane defaults.
pub fn vitals_thresholds(db_path: &Path) -> Result<VitalsThresholds, AppError> {
    let connection = db::open(db_path)?;
    let int = |key: &str, fallback: i64| -> Result<i64, AppError> {
        Ok(settings_repo::get(&connection, key)?
            .and_then(|value| value.trim().parse::<i64>().ok())
            .unwrap_or(fallback))
    };
    let float = |key: &str, fallback: f64| -> Result<f64, AppError> {
        Ok(settings_repo::get(&connection, key)?
            .and_then(|value| value.trim().parse::<f64>().ok())
            .unwrap_or(fallback))
    };
    Ok(VitalsThresholds {
        bp_systolic_max: int("vitals.normal_bp_systolic_max", 140)?,
        bp_systolic_crisis: int("vitals.normal_bp_systolic_crisis", 180)?,
        bp_diastolic_max: int("vitals.normal_bp_diastolic_max", 90)?,
        bp_diastolic_crisis: int("vitals.normal_bp_diastolic_crisis", 120)?,
        temp_f_max: float("vitals.normal_temp_f_max", 100.4)?,
        temp_f_min: float("vitals.normal_temp_f_min", 96.0)?,
        pulse_max: int("vitals.normal_pulse_max", 100)?,
        pulse_min: int("vitals.normal_pulse_min", 60)?,
        spo2_min: int("vitals.normal_spo2_min", 94)?,
        resp_max: int("vitals.normal_resp_max", 20)?,
    })
}

/// Whether completing an OPD/walk-in-lab consult requires vitals first
/// (`vitals.opd_required`, migration 068). Seeded `false`: the admin turns it
/// on once nurses are trained on the OPD vitals tab.
pub fn opd_vitals_required(connection: &Connection) -> Result<bool, AppError> {
    Ok(settings_repo::get(connection, "vitals.opd_required")?
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("true")))
}

/// Role codes (e.g. `["admin"]`) allowed to waive the vitals requirement with
/// a reason (`vitals.waiver_roles`). Unparsable or missing falls back to admin.
pub fn vitals_waiver_roles(connection: &Connection) -> Result<Vec<String>, AppError> {
    Ok(settings_repo::get(connection, "vitals.waiver_roles")?
        .and_then(|value| serde_json::from_str::<Vec<String>>(&value).ok())
        .unwrap_or_else(|| vec!["admin".to_owned()]))
}

/// Combined read for clinical clients deciding whether to disable "Complete".
pub fn opd_vitals_requirement(db_path: &Path) -> Result<OpdVitalsRequirement, AppError> {
    let connection = db::open(db_path)?;
    Ok(OpdVitalsRequirement {
        opd_required: opd_vitals_required(&connection)?,
        waiver_roles: vitals_waiver_roles(&connection)?,
    })
}

/// Default 3; anything outside 1-10 falls back to it.
pub fn prior_results_count(connection: &Connection) -> Result<u8, AppError> {
    Ok(settings_repo::get(connection, "lab.prior_results_count")?
        .and_then(|value| value.trim().parse::<u8>().ok())
        .filter(|count| (1..=10).contains(count))
        .unwrap_or(3))
}

/// The report's prior-results switch (default on).
pub fn show_prior_results(connection: &Connection) -> Result<bool, AppError> {
    Ok(settings_repo::get(connection, "lab.show_prior_results")?
        .is_none_or(|value| value.trim().eq_ignore_ascii_case("true")))
}

/// Whether linked doctors may read every patient's record, not only the
/// patients they treated (default on). Writes stay scoped either way.
pub fn doctors_see_all_patients(connection: &Connection) -> Result<bool, AppError> {
    Ok(
        settings_repo::get(connection, "clinical.doctors_see_all_patients")?
            .is_none_or(|value| value.trim().eq_ignore_ascii_case("true")),
    )
}

/// Reception's "Schedule Home Visit" dialog pre-fills from these
/// (`home_visit.default_charge_paise`/`.default_duration_minutes`, migration
/// 049); reception can always change them per visit.
pub fn home_visit_defaults(db_path: &Path) -> Result<HomeVisitDefaults, AppError> {
    let connection = db::open(db_path)?;
    let int = |key: &str, fallback: i64| -> Result<i64, AppError> {
        Ok(settings_repo::get(&connection, key)?
            .and_then(|value| value.trim().parse::<i64>().ok())
            .unwrap_or(fallback))
    };
    Ok(HomeVisitDefaults {
        default_charge_paise: int("home_visit.default_charge_paise", 200_000)?,
        default_duration_minutes: int("home_visit.default_duration_minutes", 60)?,
    })
}

pub fn prefix_from(connection: &Connection) -> Result<String, AppError> {
    let value = settings_repo::get(connection, "invoice.prefix")?
        .unwrap_or_else(|| "BCH".into())
        .trim()
        .to_uppercase();
    if value.is_empty()
        || value.len() > 10
        || !value
            .chars()
            .all(|character| character.is_ascii_uppercase() || character.is_ascii_digit())
    {
        return Err(AppError::Validation(
            "invoice.prefix must be 1-10 uppercase letters or digits".into(),
        ));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::db;

    #[test]
    fn vitals_thresholds_default_and_read_overrides() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("bch-vitals-thresholds-{nanos}.db"));
        db::run_migrations(&path).expect("migrations");

        let defaults = vitals_thresholds(&path).expect("defaults");
        assert_eq!(defaults.bp_systolic_max, 140);
        assert_eq!(defaults.bp_systolic_crisis, 180);
        assert_eq!(defaults.temp_f_max, 100.4);
        assert_eq!(defaults.spo2_min, 94);

        let connection = db::open(&path).expect("open");
        settings_repo::set(&connection, "vitals.normal_bp_systolic_max", "150").expect("override");
        drop(connection);
        let updated = vitals_thresholds(&path).expect("updated");
        assert_eq!(updated.bp_systolic_max, 150);
        assert_eq!(updated.bp_diastolic_max, 90, "untouched keys keep their default");
    }

    #[test]
    fn print_preferences_read_saved_flags_and_invoice_format() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("bch-prefs-{nanos}.db"));
        db::run_migrations(&path).expect("migrations");

        let defaults = print_preferences(&path).expect("defaults");
        assert!(defaults.auto_token_slip);
        assert!(!defaults.auto_invoice_receipt);
        assert!(!defaults.display_show_full_name);
        assert_eq!(defaults.invoice_format, "80mm");
        assert_eq!(defaults.pathologist_name, "");
        assert!(defaults.show_prior_results);
        assert_eq!(defaults.prior_results_count, 3);
        assert_eq!(defaults.accreditation_text, "");
        assert_eq!(defaults.report_footer_extra, "");

        let connection = db::open(&path).expect("open");
        settings_repo::set(&connection, "print.auto_token_slip", "false").expect("token flag");
        settings_repo::set(&connection, "print.invoice_format", "half-a4").expect("paper format");
        settings_repo::set(&connection, "queue.display_show_full_name", "TRUE").expect("name flag");
        drop(connection);
        crate::services::backup_service::set_setting(
            &path,
            "lab.pathologist_name",
            " Dr. Fatima Ahmed ",
            None,
        )
        .expect("pathologist");

        let updated = print_preferences(&path).expect("updated");
        assert!(!updated.auto_token_slip);
        assert!(!updated.auto_invoice_receipt);
        assert!(updated.display_show_full_name);
        assert_eq!(updated.pathologist_name, "Dr. Fatima Ahmed");
        assert_eq!(updated.invoice_format, "half-a4");
        std::fs::remove_file(path).ok();
    }
}
