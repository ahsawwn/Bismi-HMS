//! Desktop-only print delivery. LAN clients receive bytes only; they must
//! never drive the host's printer or file dialog.
//!
//! Every function here calls `printer_service::check_before_print` (or, for
//! the two invoice paths where the caller already picked 80mm/half-A4
//! explicitly, `printer_service::check_target`) before anything is sent to
//! Windows, so a disabled, unconfigured or missing printer fails loudly with
//! a stable `AppError` code instead of silently dropping the job or printing
//! to whatever Windows' own default printer happened to be.

use std::path::Path;

use crate::errors::AppError;
use crate::models::print_request::PrintRequest;
use crate::models::printer::PrinterTarget;
use crate::models::user::SessionUser;
use crate::services::{
    pdf_spool, print_request_service, printer_service, raw_print, report_service,
    reports::pdf::{invoice_receipt, iv_slip, token_slip},
};

fn require_clinical_pdf(kind: &str) -> Result<(), AppError> {
    if matches!(kind, "prescription" | "lab_report" | "packet") {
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
/// This writes a file, not a physical print, so the printer gate doesn't apply.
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
    let (_, printer) = printer_service::check_before_print(db_path, &request.kind)?;
    let bytes = clinical_bytes(db_path, &request, rendered)?;
    let path = report_service::save_print_request_bytes(&bytes)?;
    pdf_spool::spool_to(&path, Some(&printer))?;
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
    let (_, printer) = printer_service::check_before_print(db_path, "token_80mm")?;
    raw_print::print_to(&bytes, Some(&printer))?;
    token_slip::mark_printed(db_path, visit_id, "token", actor)
}

/// IV slips go to the same 80mm thermal printer as tokens, as ESC/POS.
pub fn print_iv_slip(db_path: &Path, visit_id: i64, actor: &SessionUser) -> Result<(), AppError> {
    let bytes = iv_slip::escpos_for(db_path, visit_id)?;
    let (_, printer) = printer_service::check_before_print(db_path, "iv_slip")?;
    raw_print::print_to(&bytes, Some(&printer))?;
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
    let (_, printer) = printer_service::check_before_print(db_path, "walkin_lab_receipt")?;
    raw_print::print_to(&bytes, Some(&printer))?;
    crate::services::audit_service::record(
        db_path,
        "print.walkin_lab_receipt",
        "visit",
        Some(&visit_id.to_string()),
        &format!("Printed walk-in lab receipt for visit {visit_id}"),
        Some(&actor.username),
    )
}

/// Render and physically print the invoice as whatever `print.routing`
/// resolves "invoice" to (thermal 80mm ESC/POS, or a spooled half-A4 PDF).
pub fn print_invoice_receipt(
    db_path: &Path,
    visit_id: i64,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let (target, printer) = printer_service::check_before_print(db_path, "invoice")?;
    match target {
        PrinterTarget::Thermal => {
            let bytes = invoice_receipt::escpos(db_path, visit_id)?;
            raw_print::print_to(&bytes, Some(&printer))?;
        }
        PrinterTarget::Desk => {
            let path = report_service::invoice_document(db_path, visit_id, Some("half-a4"))?;
            pdf_spool::spool_to(&path, Some(&printer))?;
        }
        PrinterTarget::None => unreachable!("check_before_print refuses a disabled kind"),
    }
    token_slip::mark_printed(db_path, visit_id, "invoice", actor)
}

/// 80mm invoices use the receipt engine; half-A4 stays on the PDF spool path.
/// `format`, when given, is a per-invoice override the billing desk picked
/// explicitly (see `InvoiceDialog`) and is honoured as-is; with no override
/// this falls back to whatever `print.routing` resolves "invoice" to.
pub fn print_invoice_document(
    db_path: &Path,
    visit_id: i64,
    format: Option<&str>,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let target = match format {
        Some(value) if value.eq_ignore_ascii_case("80mm") => PrinterTarget::Thermal,
        Some(_) => PrinterTarget::Desk,
        None => {
            let (route, _) = printer_service::check_before_print(db_path, "invoice")?;
            route
        }
    };
    let printer = printer_service::check_target(db_path, target)?;
    match target {
        PrinterTarget::Thermal => {
            let bytes = invoice_receipt::escpos(db_path, visit_id)?;
            raw_print::print_to(&bytes, Some(&printer))?;
        }
        PrinterTarget::Desk => {
            let path = report_service::invoice_document(db_path, visit_id, format)?;
            pdf_spool::spool_to(&path, Some(&printer))?;
        }
        PrinterTarget::None => unreachable!("target is always Thermal or Desk here"),
    }
    token_slip::mark_printed(db_path, visit_id, "invoice", actor)
}

#[cfg(test)]
#[path = "print_delivery_tests.rs"]
mod tests;
