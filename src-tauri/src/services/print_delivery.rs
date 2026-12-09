//! Desktop-only print delivery. LAN clients receive bytes only; they must
//! never drive the host's printer or file dialog.

use std::path::Path;

use crate::errors::AppError;
use crate::models::print_request::PrintRequest;
use crate::models::user::SessionUser;
use crate::services::{
    pdf_spool, print_request_service, raw_print, report_service,
    reports::pdf::{invoice_receipt, iv_slip, token_slip},
    settings_service,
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

/// A lab report or prescription the SPA rendered from its pdfme template, or the Rust document.
fn clinical_bytes(
    db_path: &Path,
    request: &PrintRequest,
    rendered: Option<Vec<u8>>,
) -> Result<Vec<u8>, AppError> {
    print_request_service::ensure_printable(request)?;
    let Some(bytes) = rendered else {
        return report_service::print_request_bytes(db_path, request.id);
    };
    if request.kind != "lab_report" && request.kind != "prescription" {
        return Err(AppError::Validation(format!(
            "{} is not rendered from a template",
            request.kind
        )));
    }
    if !bytes.starts_with(b"%PDF") {
        return Err(AppError::Validation("The report is not a PDF".into()));
    }
    Ok(bytes)
}

/// Save a released prescription/lab report to a path chosen by the desktop user.
pub fn save_clinical_pdf(
    db_path: &Path,
    request_id: i64,
    destination: &Path,
    rendered: Option<Vec<u8>>,
) -> Result<(), AppError> {
    let request = print_request_service::get(db_path, request_id)?;
    require_clinical_pdf(&request.kind)?;
    if !destination
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
    {
        return Err(AppError::Validation("Choose a .pdf destination".into()));
    }
    let bytes = clinical_bytes(db_path, &request, rendered)?;
    if let Some(parent) = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(destination, bytes)?;
    Ok(())
}

/// Generate, spool and record a physical print. Only the desktop host calls this.
pub fn print_clinical_pdf(
    db_path: &Path,
    request_id: i64,
    rendered: Option<Vec<u8>>,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let request = print_request_service::get(db_path, request_id)?;
    require_clinical_pdf(&request.kind)?;
    let bytes = clinical_bytes(db_path, &request, rendered)?;
    let path = report_service::save_print_request_bytes(&bytes)?;
    pdf_spool::spool(&path)?;
    if request.printed_at.is_none() {
        print_request_service::mark_printed(db_path, request_id, actor)?;
    }
    Ok(())
}

/// Render and physically print an 80mm token as a dithered-logo ESC/POS job.
/// Marking happens only after the raw job is accepted, so failures can retry.
pub fn print_token_slip(
    db_path: &Path,
    visit_id: i64,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let bytes = token_slip::escpos(db_path, visit_id)?;
    let printer = settings_service::thermal_printer_name(db_path)?;
    raw_print::print_to(&bytes, printer.as_deref())?;
    token_slip::mark_printed(db_path, visit_id, "token", actor)
}

/// IV slips go to the same 80mm thermal printer as tokens, as ESC/POS.
pub fn print_iv_slip(db_path: &Path, visit_id: i64, actor: &SessionUser) -> Result<(), AppError> {
    let bytes = iv_slip::escpos_for(db_path, visit_id)?;
    let printer = settings_service::thermal_printer_name(db_path)?;
    raw_print::print_to(&bytes, printer.as_deref())?;
    crate::services::audit_service::record(
        db_path,
        "print.iv_slip",
        "visit",
        Some(&visit_id.to_string()),
        &format!("Printed IV slip for visit {visit_id}"),
        Some(&actor.username),
    )
}

/// Walk-in lab receipts go to the same 80mm thermal printer as tokens.
pub fn print_walkin_lab_receipt(db_path: &Path, visit_id: i64, actor: &SessionUser) -> Result<(), AppError> {
    let bytes = crate::services::walkin_lab_service::receipt::escpos_for(db_path, visit_id)?;
    let printer = settings_service::thermal_printer_name(db_path)?;
    raw_print::print_to(&bytes, printer.as_deref())?;
    crate::services::audit_service::record(
        db_path,
        "print.walkin_lab_receipt",
        "visit",
        Some(&visit_id.to_string()),
        &format!("Printed walk-in lab receipt for visit {visit_id}"),
        Some(&actor.username),
    )
}

/// Render and physically print the 80mm invoice receipt as ESC/POS.
pub fn print_invoice_receipt(
    db_path: &Path,
    visit_id: i64,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let bytes = invoice_receipt::escpos(db_path, visit_id)?;
    let printer = settings_service::thermal_printer_name(db_path)?;
    raw_print::print_to(&bytes, printer.as_deref())?;
    token_slip::mark_printed(db_path, visit_id, "invoice", actor)
}

/// 80mm invoices use the receipt engine; half-A4 stays on the PDF spool path.
pub fn print_invoice_document(
    db_path: &Path,
    visit_id: i64,
    format: Option<&str>,
    actor: &SessionUser,
) -> Result<(), AppError> {
    if format.is_some_and(|value| value.eq_ignore_ascii_case("80mm")) {
        let bytes = invoice_receipt::escpos(db_path, visit_id)?;
        let printer = settings_service::thermal_printer_name(db_path)?;
        raw_print::print_to(&bytes, printer.as_deref())?;
    } else {
        let path = report_service::invoice_document(db_path, visit_id, format)?;
        pdf_spool::spool(&path)?;
    }
    token_slip::mark_printed(db_path, visit_id, "invoice", actor)
}

#[cfg(test)]
#[path = "print_delivery_tests.rs"]
mod tests;
