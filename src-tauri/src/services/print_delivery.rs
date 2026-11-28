//! Desktop-only delivery of released A4 clinical PDFs. LAN clients receive
//! bytes only; they must never be able to drive the host's printer or file dialog.

use std::path::Path;
use std::process::Command;

use crate::errors::AppError;
use crate::models::user::SessionUser;
use crate::services::{
    print_request_service, report_service,
    reports::pdf::{invoice_receipt, token_slip},
};

fn require_clinical_pdf(kind: &str) -> Result<(), AppError> {
    if matches!(kind, "prescription" | "lab_report") {
        Ok(())
    } else {
        Err(AppError::Validation(format!(
            "{kind} is not a clinical A4 document"
        )))
    }
}

fn spool_error(message: String) -> AppError {
    AppError::Domain {
        code: "PRINT_SPOOL_FAILED",
        message: format!("Could not send the PDF to the printer: {message}"),
    }
}

/// Save a released prescription/lab report to a path chosen by the desktop user.
pub fn save_clinical_pdf(
    db_path: &Path,
    request_id: i64,
    destination: &Path,
) -> Result<(), AppError> {
    let request = print_request_service::get(db_path, request_id)?;
    require_clinical_pdf(&request.kind)?;
    print_request_service::ensure_printable(&request)?;
    if !destination
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
    {
        return Err(AppError::Validation("Choose a .pdf destination".into()));
    }
    let bytes = report_service::print_request_bytes(db_path, request_id)?;
    if let Some(parent) = destination.parent().filter(|path| !path.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(destination, bytes)?;
    Ok(())
}

/// Generate, spool and record a physical print. Only the desktop host calls this.
pub fn print_clinical_pdf(
    db_path: &Path,
    request_id: i64,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let request = print_request_service::get(db_path, request_id)?;
    require_clinical_pdf(&request.kind)?;
    let path = report_service::print_request_pdf(db_path, request_id)?;
    spool(&path)?;
    if request.printed_at.is_none() {
        print_request_service::mark_printed(db_path, request_id, actor)?;
    }
    Ok(())
}

/// Generate and physically print an 80mm token slip. Marking happens only after
/// the spool command succeeds, so a failed print stays available for retry.
pub fn print_token_slip(
    db_path: &Path,
    visit_id: i64,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let path = token_slip::generate(db_path, visit_id)?;
    spool(&path)?;
    token_slip::mark_printed(db_path, visit_id, "token", actor)
}

/// Generate and physically print the 80mm invoice receipt.
pub fn print_invoice_receipt(
    db_path: &Path,
    visit_id: i64,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let path = invoice_receipt::generate(db_path, visit_id)?;
    spool(&path)?;
    token_slip::mark_printed(db_path, visit_id, "invoice", actor)
}

/// Generate and physically print either invoice format on the desktop host.
pub fn print_invoice_document(
    db_path: &Path,
    visit_id: i64,
    format: Option<&str>,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let path = report_service::invoice_document(db_path, visit_id, format)?;
    spool(&path)?;
    token_slip::mark_printed(db_path, visit_id, "invoice", actor)
}

#[cfg(target_os = "windows")]
fn powershell_print_script(path: &Path) -> String {
    let escaped = path.to_string_lossy().replace('\'', "''");
    format!("Start-Process -LiteralPath '{escaped}' -Verb Print")
}

#[cfg(target_os = "windows")]
fn spool(path: &Path) -> Result<(), AppError> {
    let status = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
        ])
        .arg(powershell_print_script(path))
        .status()
        .map_err(|error| spool_error(error.to_string()))?;
    if status.success() {
        Ok(())
    } else {
        Err(spool_error(format!("print command exited with {status}")))
    }
}

#[cfg(not(target_os = "windows"))]
fn spool(path: &Path) -> Result<(), AppError> {
    let status = Command::new("lp")
        .arg(path)
        .status()
        .map_err(|error| spool_error(error.to_string()))?;
    if status.success() {
        Ok(())
    } else {
        Err(spool_error(format!("lp exited with {status}")))
    }
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    #[test]
    fn powershell_print_script_escapes_quoted_paths() {
        assert_eq!(
            powershell_print_script(Path::new(r"C:\Hospital's reports\rx.pdf")),
            "Start-Process -LiteralPath 'C:\\Hospital''s reports\\rx.pdf' -Verb Print"
        );
    }
}
