use std::path::{Path, PathBuf};

use chrono::Local;

use crate::db::{
    self,
    repositories::{backup_repo, settings_repo},
};
use crate::errors::AppError;
use crate::models::backup::RestoreResult;
use crate::services::{audit_service, lan_guard, raast_qr};

fn stamp() -> String {
    Local::now().format("%Y%m%d_%H%M%S_%3f").to_string()
}

fn same_path(left: &Path, right: &Path) -> bool {
    left.canonicalize().ok() == right.canonicalize().ok()
}

/// Copies the live database using SQLite's VACUUM INTO so the backup is
/// consistent even while the app is running. Filenames contain only a
/// timestamp — never patient data or user-supplied text.
pub fn backup(
    db_path: &Path,
    destination: &Path,
    actor: Option<&str>,
) -> Result<PathBuf, AppError> {
    let target = if destination.is_dir() {
        destination.join(format!("bismi_backup_{}.db", stamp()))
    } else {
        destination.to_path_buf()
    };
    if same_path(&target, db_path) {
        return Err(AppError::Validation(
            "backup destination must differ from the live database".into(),
        ));
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let connection = db::open(db_path)?;
    backup_repo::vacuum_into(&connection, &target)?;
    drop(connection);
    let documents = copy_documents(db_path, &target)?;

    audit_service::record(
        db_path,
        "backup.created",
        "database",
        None,
        &format!(
            "Backup created: {} ({documents} saved documents)",
            target.file_name().unwrap_or_default().to_string_lossy()
        ),
        actor,
    )?;
    Ok(target)
}

/// The patient document library (`documents/` beside the database) goes next
/// to the database copy as `{backup name}_documents/`, same tree. Returns the
/// number of files copied; no library yet copies nothing.
fn copy_documents(db_path: &Path, target: &Path) -> Result<usize, AppError> {
    let source = db_path.parent().unwrap_or(Path::new(".")).join("documents");
    if !source.is_dir() {
        return Ok(0);
    }
    let stem = target.file_stem().unwrap_or_default().to_string_lossy();
    let destination = target.with_file_name(format!("{stem}_documents"));
    copy_tree(&source, &destination)
}

fn copy_tree(from: &Path, to: &Path) -> Result<usize, AppError> {
    std::fs::create_dir_all(to)?;
    let mut copied = 0;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            copied += copy_tree(&path, &to.join(entry.file_name()))?;
        } else {
            std::fs::copy(&path, to.join(entry.file_name()))?;
            copied += 1;
        }
    }
    Ok(copied)
}

/// Restores from a chosen backup. A timestamped safety backup of the current
/// database is always taken first, and the candidate is quick-checked before
/// it replaces the live file.
pub fn restore(
    db_path: &Path,
    source: &Path,
    actor: Option<&str>,
) -> Result<RestoreResult, AppError> {
    if !source.is_file() {
        return Err(AppError::Validation("backup file does not exist".into()));
    }
    if same_path(source, db_path) {
        return Err(AppError::Validation(
            "backup source must differ from the live database".into(),
        ));
    }

    let parent = db_path
        .parent()
        .ok_or_else(|| AppError::Validation("database path has no parent directory".into()))?;
    let safety = parent.join(format!("bismi_pre_restore_{}.db", stamp()));
    {
        let connection = db::open(db_path)?;
        backup_repo::vacuum_into(&connection, &safety)?;
    }

    let temporary = parent.join(format!("bismi_restore_tmp_{}.db", stamp()));
    std::fs::copy(source, &temporary)?;
    {
        let candidate = db::open(&temporary)?;
        backup_repo::quick_check(&candidate)?;
    }

    std::fs::remove_file(db_path)?;
    if let Err(error) = std::fs::rename(&temporary, db_path) {
        // Best-effort rollback: put the original back from the safety backup.
        std::fs::copy(&safety, db_path).ok();
        std::fs::remove_file(&temporary).ok();
        return Err(error.into());
    }
    db::run_migrations(db_path)?;

    audit_service::record(
        db_path,
        "restore.completed",
        "database",
        None,
        &format!(
            "Database restored from {}; safety backup: {}",
            source.file_name().unwrap_or_default().to_string_lossy(),
            safety.file_name().unwrap_or_default().to_string_lossy()
        ),
        actor,
    )?;
    Ok(RestoreResult {
        safety_backup: safety.to_string_lossy().to_string(),
    })
}

/// Validate the small, well-known settings keys exposed in the UI.
fn int_range(key: &str, value: &str, min: i64, max: i64) -> Result<(), AppError> {
    match value.parse::<i64>() {
        Ok(number) if (min..=max).contains(&number) => Ok(()),
        _ => Err(AppError::Validation(format!("{key} must be a whole number {min}-{max}"))),
    }
}

/// `ot.procedure_list`: a JSON array of up to 300 distinct names (1-200 chars).
fn validate_procedure_list(value: &str) -> Result<(), AppError> {
    let list: Vec<String> = serde_json::from_str(value)
        .map_err(|_| AppError::Validation("ot.procedure_list must be a JSON array of names".into()))?;
    let mut seen = std::collections::HashSet::new();
    if list.len() > 300
        || list.iter().any(|name| name.trim().is_empty() || name.chars().count() > 200 || !seen.insert(name.trim().to_lowercase()))
    {
        return Err(AppError::Validation("Procedures must be up to 300 distinct names of 1-200 characters".into()));
    }
    Ok(())
}

/// `vitals.waiver_roles`: JSON array of role codes allowed to complete an
/// OPD consult without vitals, with a reason. Admin is implicit elsewhere,
/// but stays an explicit, editable entry here like every other role code.
/// `print.routing`: a JSON object of document kind → `"thermal"|"desk"|"none"`.
/// Unknown kinds or a target a kind doesn't support (an ESC/POS-only slip
/// sent to "desk") are rejected outright, rather than silently ignored and
/// surprising someone later.
fn validate_print_routing(value: &str) -> Result<(), AppError> {
    use crate::models::printer::routing_kind;
    let routing: std::collections::HashMap<String, String> = serde_json::from_str(value)
        .map_err(|_| AppError::Validation("print.routing must be a JSON object".into()))?;
    for (kind, target) in &routing {
        let Some(row) = routing_kind(kind) else {
            return Err(AppError::Validation(format!("print.routing: unknown document kind {kind}")));
        };
        if !row.allowed.contains(&target.as_str()) {
            return Err(AppError::Validation(format!(
                "print.routing: {kind} can only be {}",
                row.allowed.join(", ")
            )));
        }
    }
    Ok(())
}

fn validate_waiver_roles(value: &str) -> Result<(), AppError> {
    let roles: Vec<String> = serde_json::from_str(value)
        .map_err(|_| AppError::Validation("vitals.waiver_roles must be a JSON array of role codes".into()))?;
    const CODES: [&str; 8] = [
        "admin", "reception", "doctor", "lab", "pharmacy", "accountant", "nurse", "cleaner",
    ];
    if roles.is_empty() || roles.iter().any(|code| !CODES.contains(&code.as_str())) {
        return Err(AppError::Validation(format!(
            "vitals.waiver_roles must be 1 or more of: {}",
            CODES.join(", ")
        )));
    }
    Ok(())
}

/// `ot.default_anesthesia`: JSON object procedure → anesthesia type.
fn validate_default_anesthesia(value: &str) -> Result<(), AppError> {
    let map: std::collections::BTreeMap<String, String> = serde_json::from_str(value)
        .map_err(|_| AppError::Validation("ot.default_anesthesia must be a JSON object".into()))?;
    const TYPES: [&str; 7] = ["general", "spinal", "epidural", "local", "sedation", "regional", "combined"];
    if map.len() > 300 || map.values().any(|kind| !TYPES.contains(&kind.as_str())) {
        return Err(AppError::Validation("Unknown anesthesia type in ot.default_anesthesia".into()));
    }
    Ok(())
}

pub fn validate_setting(key: &str, value: &str) -> Result<(), AppError> {
    let trimmed = value.trim();
    match key {
        "hospital.name" => {
            if trimmed.is_empty() || trimmed.len() > 100 {
                return Err(AppError::Validation(
                    "hospital.name must be 1-100 characters".into(),
                ));
            }
        }
        "hospital.address" | "hospital.phone" | "hospital.alt_phone" | "hospital.email"
        | "hospital.website" | "hospital.reg_no" | "hospital.gst_no" | "hospital.timezone" => {
            if trimmed.len() > 200 {
                return Err(AppError::Validation(format!(
                    "{key} must be at most 200 characters"
                )));
            }
        }
        lan_guard::OVERRIDE_KEY => lan_guard::validate_override(trimmed)?,
        "branding.credit_enabled" => {
            if trimmed != "true" && trimmed != "false" {
                return Err(AppError::Validation("branding.credit_enabled must be true or false".into()));
            }
        }
        "branding.credit_username" | "branding.credit_website" | "branding.credit_format" => {
            if trimmed.chars().count() > 120 {
                return Err(AppError::Validation(format!("{key} must be at most 120 characters")));
            }
        }
        "hospital.brand_color" => {
            let valid = trimmed.len() == 7
                && trimmed.starts_with('#')
                && trimmed[1..]
                    .chars()
                    .all(|character| character.is_ascii_hexdigit());
            if !valid {
                return Err(AppError::Validation(
                    "hospital.brand_color must be a #RRGGBB colour".into(),
                ));
            }
        }
        "hospital.business_cutover" => {
            let bytes = trimmed.as_bytes();
            let hour = trimmed.get(..2).and_then(|value| value.parse::<u8>().ok());
            let minute = trimmed.get(3..).and_then(|value| value.parse::<u8>().ok());
            let valid = bytes.len() == 5
                && bytes[2] == b':'
                && bytes[..2].iter().all(u8::is_ascii_digit)
                && bytes[3..].iter().all(u8::is_ascii_digit)
                && hour.is_some_and(|value| value < 24)
                && minute.is_some_and(|value| value < 60);
            if !valid {
                return Err(AppError::Validation(
                    "hospital.business_cutover must be HH:MM".into(),
                ));
            }
        }
        "iv.catalog_fluids" | "iv.catalog_additives" | "pharmacy.night_defaults" => {
            if trimmed.len() > 2000 {
                return Err(AppError::Validation(format!(
                    "{key} must be at most 2000 characters"
                )));
            }
        }
        "hospital.logo_path" => {
            if trimmed.len() > 500 {
                return Err(AppError::Validation(
                    "hospital.logo_path must be at most 500 characters".into(),
                ));
            }
        }
        "invoice.prefix" => {
            let prefix = trimmed.to_uppercase();
            if prefix.is_empty()
                || prefix.len() > 10
                || !prefix
                    .chars()
                    .all(|character| character.is_ascii_uppercase() || character.is_ascii_digit())
            {
                return Err(AppError::Validation(
                    "invoice.prefix must be 1-10 uppercase letters or digits".into(),
                ));
            }
        }
        "currency" => {
            if trimmed != "PKR" {
                return Err(AppError::Validation(
                    "currency must be PKR (all amounts are stored in paisa)".into(),
                ));
            }
        }
        "server.port" => {
            let port: u16 = trimmed.parse().map_err(|_| {
                AppError::Validation("server.port must be a port between 1 and 65535".into())
            })?;
            if port == 0 {
                return Err(AppError::Validation(
                    "server.port must be a port between 1 and 65535".into(),
                ));
            }
        }
        "server.enabled"
        | "queue.show_full_name"
        | "queue.display_show_full_name"
        | "print.auto_token_slip"
        | "print.auto_invoice_receipt"
        | "print.thermal_logo_enabled"
        | "raast.enabled"
        | "payment.jazzcash_enabled"
        | "payment.easypaisa_enabled"
        | "payments.require_reference_for_non_cash"
        | "lab.show_prior_results"
        | "bloodbank.enabled"
        | "bloodbank.require_second_verification"
        | "bloodbank.require_reaction_review"
        | "bloodbank.crossmatch_for_surgery"
        | "ot.enabled"
        | "ot.safety_checklist_required"
        | "clinical.doctors_see_all_patients"
        | "prescription.show_vitals"
        | "prescription.show_advised_tests"
        | "prescription.show_drug_purpose"
        | "vitals.opd_required"
        | "qr_attendance.enabled"
        | "qr_attendance.require_lan"
        | "qr_attendance.otp_fallback" => {
            if trimmed != "true" && trimmed != "false" {
                return Err(AppError::Validation(format!("{key} must be true or false")));
            }
        }
        "qr_attendance.token_ttl_seconds" | "qr_attendance.refresh_interval_seconds" => {
            let seconds: i64 = trimmed
                .parse()
                .map_err(|_| AppError::Validation(format!("{key} must be a number of seconds")))?;
            if !(10..=300).contains(&seconds) {
                return Err(AppError::Validation(format!("{key} must be between 10 and 300 seconds")));
            }
        }
        "queue.display_message" => {
            if trimmed.len() > 200 {
                return Err(AppError::Validation(
                    "queue.display_message must be at most 200 characters".into(),
                ));
            }
        }
        "lab.pathologist_name" | "lab.pathologist_pmdc" => {
            let limit = if key == "lab.pathologist_name" { 100 } else { 50 };
            if trimmed.chars().count() > limit {
                return Err(AppError::Validation(format!(
                    "{key} must be at most {limit} characters"
                )));
            }
        }
        "lab.prior_results_count" => {
            if !trimmed.parse::<u8>().is_ok_and(|count| (1..=10).contains(&count)) {
                return Err(AppError::Validation(
                    "lab.prior_results_count must be 1-10".into(),
                ));
            }
        }
        "raast.merchant_id" => text_limit(key, trimmed, 40)?,
        "raast.merchant_name" => text_limit(key, trimmed, 25)?,
        "raast.merchant_city" => text_limit(key, trimmed, 15)?,
        "raast.mcc" => {
            if trimmed.len() != 4 || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(AppError::Validation("raast.mcc must be 4 digits".into()));
            }
        }
        "payment.jazzcash_number" | "payment.easypaisa_number" => {
            let allowed = |byte: u8| byte.is_ascii_digit() || matches!(byte, b'+' | b'-' | b' ');
            if trimmed.len() > 20 || !trimmed.bytes().all(allowed) {
                return Err(AppError::Validation(format!(
                    "{key} must be a phone number of at most 20 characters"
                )));
            }
        }
        "print.thermal_printer_name" | "print.desk_printer_name" => {
            if trimmed.len() > 200 {
                return Err(AppError::Validation(format!(
                    "{key} must be at most 200 characters"
                )));
            }
        }
        "print.routing" => validate_print_routing(trimmed)?,
        "print.thermal_footer_message" => {
            if trimmed.is_empty() || trimmed.len() > 100 {
                return Err(AppError::Validation(
                    "print.thermal_footer_message must be 1-100 characters".into(),
                ));
            }
        }
        "print.invoice_format" => {
            if trimmed != "80mm" && trimmed != "half-a4" {
                return Err(AppError::Validation(
                    "print.invoice_format must be 80mm or half-a4".into(),
                ));
            }
        }
        "print.thermal_paper_width" => {
            if trimmed != "80mm" && trimmed != "58mm" {
                return Err(AppError::Validation(
                    "print.thermal_paper_width must be 80mm or 58mm".into(),
                ));
            }
        }
        "print.thermal_hospital_font" => {
            if !matches!(trimmed, "regular" | "bold" | "double-height") {
                return Err(AppError::Validation(
                    "print.thermal_hospital_font must be regular, bold or double-height".into(),
                ));
            }
        }
        "print.thermal_line_gap_dots" => {
            let gap = trimmed.parse::<u8>().map_err(|_| {
                AppError::Validation("print.thermal_line_gap_dots must be 0-8".into())
            })?;
            if gap > 8 {
                return Err(AppError::Validation(
                    "print.thermal_line_gap_dots must be 0-8".into(),
                ));
            }
        }
        "bloodbank.expiry_warning_days" => int_range(key, trimmed, 1, 90)?,
        "bloodbank.low_stock_threshold" => int_range(key, trimmed, 0, 100)?,
        "ot.report_hours_before" => int_range(key, trimmed, 0, 24)?,
        "ot.npo_hours" => int_range(key, trimmed, 0, 24)?,
        "vitals.waiver_roles" => validate_waiver_roles(trimmed)?,
        "ot.procedure_list" => validate_procedure_list(trimmed)?,
        "ot.default_anesthesia" => validate_default_anesthesia(trimmed)?,
        _ => return Err(AppError::Validation(format!("unknown setting key: {key}"))),
    }
    Ok(())
}

/// Printable ASCII: these values end up inside a QR payment code.
fn text_limit(key: &str, value: &str, max: usize) -> Result<(), AppError> {
    let printable = |byte: u8| byte.is_ascii_graphic() || byte == b' ';
    if value.len() > max || !value.bytes().all(printable) {
        return Err(AppError::Validation(format!(
            "{key} must be at most {max} English letters, digits or symbols"
        )));
    }
    Ok(())
}

pub fn set_setting(
    db_path: &Path,
    key: &str,
    value: &str,
    actor: Option<&str>,
) -> Result<(), AppError> {
    validate_setting(key, value)?;
    let normalized = match key {
        "invoice.prefix" | "currency" => value.trim().to_uppercase(),
        _ => value.trim().to_owned(),
    };
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    settings_repo::set(&transaction, key, &normalized)?;
    if key.starts_with("raast.") {
        raast_qr::assert_ready(&transaction)?;
    }
    audit_service::record_in(
        &transaction,
        "settings.updated",
        "settings",
        Some(key),
        &format!("{key} updated"),
        actor,
    )?;
    transaction.commit()?;
    if key == lan_guard::OVERRIDE_KEY {
        // Applies to the next request; no server restart needed.
        lan_guard::invalidate();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::db::repositories::settings_repo;

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-backup-test-{nanos}.db"))
    }

    #[test]
    fn backup_and_restore_preserve_settings_with_safety_copy() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        set_setting(&path, "hospital.name", "Test Hospital", None).expect("setting");
        let backup_path = backup(&path, &path.with_extension("backup.db"), None).expect("backup");
        set_setting(&path, "hospital.name", "Changed Hospital", None).expect("second setting");

        let result = restore(&path, &backup_path, None).expect("restore");
        assert!(Path::new(&result.safety_backup).is_file());
        let connection = db::open(&path).expect("restored connection");
        assert_eq!(
            settings_repo::get(&connection, "hospital.name")
                .expect("get")
                .as_deref(),
            Some("Test Hospital")
        );
        drop(connection);
        std::fs::remove_file(path).ok();
        std::fs::remove_file(backup_path).ok();
        std::fs::remove_file(result.safety_backup).ok();
    }

    #[test]
    fn rejects_unknown_and_wrong_currency_settings() {
        assert!(validate_setting("unknown.key", "x").is_err());
        assert!(validate_setting("currency", "INR").is_err());
        assert!(validate_setting("invoice.prefix", "bad prefix").is_err());
        assert!(validate_setting("hospital.name", "Good Hospital").is_ok());
        assert!(validate_setting("hospital.alt_phone", "03001234567").is_ok());
        assert!(validate_setting("hospital.email", "office@example.com").is_ok());
        assert!(validate_setting("hospital.brand_color", "#0d9488").is_ok());
        assert!(validate_setting("hospital.brand_color", "teal").is_err());
        assert!(validate_setting("hospital.business_cutover", "03:00").is_ok());
        assert!(validate_setting("hospital.business_cutover", "25:00").is_err());
        assert!(validate_setting("iv.catalog_fluids", "Saline\nDextrose").is_ok());
        assert!(validate_setting("pharmacy.night_defaults", "Paracetamol: 10").is_ok());
        assert!(validate_setting("server.port", "3777").is_ok());
        assert!(validate_setting("server.enabled", "true").is_ok());
        assert!(validate_setting("print.thermal_logo_enabled", "true").is_ok());
        assert!(validate_setting("print.thermal_logo_enabled", "yes").is_err());
        assert!(validate_setting("print.thermal_hospital_font", "double-height").is_ok());
        assert!(validate_setting("print.thermal_hospital_font", "huge").is_err());
        assert!(validate_setting("print.thermal_line_gap_dots", "4").is_ok());
        assert!(validate_setting("print.thermal_line_gap_dots", "9").is_err());
        assert!(validate_setting("print.thermal_paper_width", "58mm").is_ok());
        assert!(validate_setting("print.thermal_paper_width", "a4").is_err());
    }
}
