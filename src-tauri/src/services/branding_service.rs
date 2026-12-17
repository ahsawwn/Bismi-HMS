//! Developer credit printed at the foot of generated PDFs: small, gray, last
//! thing on the page. One rule for both engines: the Rust builders call
//! `credit`, the pdfme path receives `credit_for_kind` with its template.
//! Clinical and legal documents never carry it (`EXCLUDED_KINDS`).

use std::path::Path;

use rusqlite::Connection;

use crate::db::{self, repositories::settings_repo};
use crate::errors::AppError;

/// Kept clean for audit and legal review.
pub const EXCLUDED_KINDS: [&str; 4] = [
    "cross_match_report",
    "transfusion_record",
    "blood_issue_slip_80mm",
    "safety_checklist",
];

pub const DEFAULT_FORMAT: &str = "{username} · {website}";

/// The credit line, or `None` when it is switched off or would be empty.
pub fn credit_in(connection: &Connection) -> Result<Option<String>, AppError> {
    let get = |key: &str| settings_repo::get(connection, key);
    let enabled = get("branding.credit_enabled")?
        .is_none_or(|value| value.trim().eq_ignore_ascii_case("true"));
    Ok(format_credit(
        enabled,
        get("branding.credit_format")?.as_deref(),
        get("branding.credit_username")?.as_deref().unwrap_or(""),
        get("branding.credit_website")?.as_deref().unwrap_or(""),
    ))
}

pub fn credit(db_path: &Path) -> Result<Option<String>, AppError> {
    credit_in(&db::open(db_path)?)
}

/// `credit` unless `kind` is one of the clinical/legal exceptions.
pub fn credit_for_kind(db_path: &Path, kind: &str) -> Result<Option<String>, AppError> {
    if EXCLUDED_KINDS.contains(&kind) {
        return Ok(None);
    }
    credit(db_path)
}

/// Pure formatter: fills `{username}` / `{website}` and trims separators left
/// dangling by a blank field ("· ahsawwn.com" → "ahsawwn.com").
pub fn format_credit(enabled: bool, format: Option<&str>, username: &str, website: &str) -> Option<String> {
    let (username, website) = (username.trim(), website.trim());
    if !enabled || (username.is_empty() && website.is_empty()) {
        return None;
    }
    let format = format.map(str::trim).filter(|f| !f.is_empty()).unwrap_or(DEFAULT_FORMAT);
    let text = format.replace("{username}", username).replace("{website}", website);
    let separators: &[char] = &[' ', '·', '|', '-', '–', '—', ',', '/'];
    let text = text.trim_matches(separators).split_whitespace().collect::<Vec<_>>().join(" ");
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_format() {
        assert_eq!(format_credit(true, None, "ahsawwn", "ahsawwn.com").as_deref(), Some("ahsawwn · ahsawwn.com"));
    }

    #[test]
    fn custom_formats() {
        assert_eq!(
            format_credit(true, Some("Powered by {website}"), "ahsawwn", "ahsawwn.com").as_deref(),
            Some("Powered by ahsawwn.com")
        );
        assert_eq!(
            format_credit(true, Some("{username} | {website}"), "ahsawwn-support", "ahsawwn.com").as_deref(),
            Some("ahsawwn-support | ahsawwn.com")
        );
    }

    #[test]
    fn off_or_empty_gives_nothing() {
        assert_eq!(format_credit(false, None, "a", "b"), None);
        assert_eq!(format_credit(true, None, " ", ""), None);
        assert_eq!(format_credit(true, None, "", "ahsawwn.com").as_deref(), Some("ahsawwn.com"));
    }

    fn migrated() -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let path = std::env::temp_dir().join(format!("bismi-branding-{nanos}.db"));
        db::run_migrations(&path).expect("migrations");
        path
    }

    #[test]
    fn settings_drive_the_credit_on_both_engines() {
        use crate::services::backup_service::set_setting;
        use crate::services::reports::pdf::pdf_thermal::ThermalDoc;
        let path = migrated();
        assert_eq!(credit(&path).expect("read").as_deref(), Some("ahsawwn · ahsawwn.com"));
        let template = crate::services::pdf_template_service::get_active_template(&path, "prescription_a4").expect("template");
        assert_eq!(template.credit.as_deref(), Some("ahsawwn · ahsawwn.com"));

        let slip = |path: &Path| ThermalDoc::new(80.0).with_credit(credit(path).expect("read")).into_bytes().expect("pdf");
        let with = slip(&path);

        set_setting(&path, "branding.credit_enabled", "false", None).expect("off");
        assert_eq!(credit(&path).expect("read"), None);
        assert_eq!(crate::services::pdf_template_service::get_active_template(&path, "token_80mm").expect("t").credit, None);
        assert!(slip(&path).len() < with.len(), "no credit text when off");
        assert!(set_setting(&path, "branding.credit_enabled", "maybe", None).is_err());

        set_setting(&path, "branding.credit_enabled", "true", None).expect("on");
        set_setting(&path, "branding.credit_format", "Powered by {website}", None).expect("format");
        assert_eq!(credit(&path).expect("read").as_deref(), Some("Powered by ahsawwn.com"));
        set_setting(&path, "branding.credit_username", "ahsawwn-support", None).expect("user");
        set_setting(&path, "branding.credit_format", "{username} | {website}", None).expect("format");
        assert_eq!(credit(&path).expect("read").as_deref(), Some("ahsawwn-support | ahsawwn.com"));
        for kind in EXCLUDED_KINDS {
            assert_eq!(credit_for_kind(&path, kind).expect("read"), None);
        }
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn clinical_kinds_are_excluded() {
        let path = std::env::temp_dir().join("bismi-branding-never-opened.db");
        for kind in EXCLUDED_KINDS {
            assert_eq!(credit_for_kind(&path, kind).expect("no db read"), None);
        }
    }
}
