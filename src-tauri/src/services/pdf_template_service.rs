use std::collections::BTreeMap;
use std::path::Path;

use crate::db;
use crate::db::repositories::{pdf_template_repo, settings_repo, user_repo};
use crate::errors::AppError;
use crate::models::pdf_template::{PdfTemplate, SavePdfTemplate};
use crate::services::audit_service;

#[cfg(test)]
mod pdf_template_tests;

/// (kind, display name, paper width mm, paper height mm).
const KINDS: [(&str, &str, f64, f64); 14] = [
    ("token_80mm", "Token slip 80mm", 80.0, 200.0),
    ("invoice_80mm", "Invoice 80mm", 80.0, 260.0),
    ("invoice_a4", "Invoice A4", 210.0, 297.0),
    ("invoice_a4_half", "Invoice A5", 148.0, 210.0),
    ("prescription_a4", "Prescription A4", 210.0, 297.0),
    ("lab_report_a4", "Lab report A4", 210.0, 297.0),
    ("day_book_a4", "Day book A4", 210.0, 297.0),
    ("shift_closing_a4", "Shift closing A4", 210.0, 297.0),
    ("payroll_slip_a4", "Payslip A4", 210.0, 297.0),
    ("payroll_summary_a4", "Payroll summary A4", 210.0, 297.0),
    ("external_lab_a4", "External lab A4", 210.0, 297.0),
    ("iv_order_80mm", "IV pharmacy slip 80mm", 80.0, 100.0),
    ("walkin_lab_receipt_80mm", "Walk-in lab receipt 80mm", 80.0, 140.0),
    ("patient_statement_a4", "Patient statement A4", 210.0, 297.0),
];

pub const ENGINE_PDFME: &str = "pdfme";
pub const ENGINE_PRINTPDF: &str = "printpdf";

fn engine_key(kind: &str) -> String {
    format!("pdf.engine.{kind}")
}

fn normalize_engine(value: &str) -> Result<&'static str, AppError> {
    if value.eq_ignore_ascii_case(ENGINE_PDFME) {
        Ok(ENGINE_PDFME)
    } else if value.eq_ignore_ascii_case(ENGINE_PRINTPDF) {
        Ok(ENGINE_PRINTPDF)
    } else {
        Err(AppError::Validation(
            "pdf engine must be pdfme or printpdf".into(),
        ))
    }
}

/// Effective engine for one kind. The per-kind setting wins; the global
/// setting is only a legacy override. A missing setting means printpdf, so no
/// unverified template renders; `lab_report_a4` ships on pdfme (migration 026).
pub fn engine_for(db_path: &Path, kind: Option<&str>) -> Result<String, AppError> {
    let connection = db::open(db_path)?;
    let value = match kind {
        Some(kind) => {
            metadata(kind)?;
            settings_repo::get(&connection, &engine_key(kind))?
        }
        None => settings_repo::get(&connection, "pdf.engine")?,
    };
    Ok(value
        .as_deref()
        .and_then(|value| normalize_engine(value).ok())
        .unwrap_or(ENGINE_PRINTPDF)
        .to_owned())
}

pub fn list_engines(db_path: &Path) -> Result<BTreeMap<String, String>, AppError> {
    let connection = db::open(db_path)?;
    KINDS
        .iter()
        .map(|(kind, _, _, _)| {
            let engine = settings_repo::get(&connection, &engine_key(kind))?
                .as_deref()
                .and_then(|value| normalize_engine(value).ok())
                .unwrap_or(ENGINE_PRINTPDF)
                .to_owned();
            Ok(((*kind).to_owned(), engine))
        })
        .collect::<Result<_, AppError>>()
}

/// Admin-only flip. A kind is switched to pdfme only after its side-by-side
/// comparison has been signed off.
pub fn set_engine(
    db_path: &Path,
    kind: &str,
    engine: &str,
    actor: &str,
) -> Result<String, AppError> {
    metadata(kind)?;
    let normalized = normalize_engine(engine)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    settings_repo::set(&transaction, &engine_key(kind), normalized)?;
    audit_service::record_in(
        &transaction,
        "pdf_template.engine_changed",
        "pdf_template",
        Some(kind),
        &format!("{kind} PDF engine changed to {normalized}"),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(normalized.to_owned())
}

fn builtin_json(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "token_80mm" => include_str!("../pdf_builtins/token_80mm.json"),
        "invoice_80mm" => include_str!("../pdf_builtins/invoice_80mm.json"),
        "invoice_a4" => include_str!("../pdf_builtins/invoice_a4.json"),
        "invoice_a4_half" => include_str!("../pdf_builtins/invoice_a4_half.json"),
        "prescription_a4" => include_str!("../pdf_builtins/prescription_a4.json"),
        "lab_report_a4" => include_str!("../pdf_builtins/lab_report_a4.json"),
        "day_book_a4" => include_str!("../pdf_builtins/day_book_a4.json"),
        "shift_closing_a4" => include_str!("../pdf_builtins/shift_closing_a4.json"),
        "payroll_slip_a4" => include_str!("../pdf_builtins/payroll_slip_a4.json"),
        "payroll_summary_a4" => include_str!("../pdf_builtins/payroll_summary_a4.json"),
        "external_lab_a4" => include_str!("../pdf_builtins/external_lab_a4.json"),
        "iv_order_80mm" => include_str!("../pdf_builtins/iv_order_80mm.json"),
        "walkin_lab_receipt_80mm" => include_str!("../pdf_builtins/walkin_lab_receipt_80mm.json"),
        "patient_statement_a4" => include_str!("../pdf_builtins/patient_statement_a4.json"),
        _ => return None,
    })
}

fn metadata(kind: &str) -> Result<(&'static str, f64, f64), AppError> {
    KINDS
        .iter()
        .find(|item| item.0 == kind)
        .map(|item| (item.1, item.2, item.3))
        .ok_or_else(|| AppError::NotFound(format!("pdf template {kind}")))
}

fn builtin(kind: &str) -> Result<PdfTemplate, AppError> {
    let (name, width, height) = metadata(kind)?;
    Ok(PdfTemplate {
        id: 0,
        kind: kind.to_owned(),
        name: name.to_owned(),
        paper_width_mm: width,
        paper_height_mm: height,
        template_json: builtin_json(kind)
            .ok_or_else(|| AppError::NotFound(format!("pdf template {kind}")))?
            .to_owned(),
        is_builtin: true,
        version: 1,
        updated_at: String::new(),
        updated_by: None,
        credit: None,
    })
}

fn merged(saved: Option<PdfTemplate>, kind: &str) -> Result<PdfTemplate, AppError> {
    match saved {
        Some(template) => Ok(template),
        None => builtin(kind),
    }
}

pub fn list(db_path: &Path) -> Result<Vec<PdfTemplate>, AppError> {
    let connection = db::open(db_path)?;
    let saved = pdf_template_repo::all(&connection)?;
    KINDS
        .iter()
        .map(|(kind, _, _, _)| merged(saved.iter().find(|item| item.kind == *kind).cloned(), kind))
        .collect()
}

pub fn get(db_path: &Path, kind: &str) -> Result<PdfTemplate, AppError> {
    metadata(kind)?;
    let connection = db::open(db_path)?;
    let mut template = merged(pdf_template_repo::find(&connection, kind)?, kind)?;
    template.credit = crate::services::branding_service::credit_for_kind(db_path, kind)?;
    Ok(template)
}

fn validate(input: &SavePdfTemplate) -> Result<(), AppError> {
    if input.name.trim().is_empty() {
        return Err(AppError::Validation("name is required".into()));
    }
    if !input.paper_width_mm.is_finite() || input.paper_width_mm <= 0.0 {
        return Err(AppError::Validation("paper width must be positive".into()));
    }
    if !input.paper_height_mm.is_finite() || input.paper_height_mm <= 0.0 {
        return Err(AppError::Validation("paper height must be positive".into()));
    }
    let value: serde_json::Value = serde_json::from_str(&input.template_json)
        .map_err(|error| AppError::Validation(format!("invalid template JSON: {error}")))?;
    if !value.is_object() || value.get("schemas").is_none() {
        return Err(AppError::Validation(
            "template JSON must contain schemas".into(),
        ));
    }
    Ok(())
}

pub fn save(
    db_path: &Path,
    kind: &str,
    input: SavePdfTemplate,
    actor: &str,
) -> Result<PdfTemplate, AppError> {
    metadata(kind)?;
    validate(&input)?;
    let mut connection = db::open(db_path)?;
    let actor_id = user_repo::find_by_username(&connection, actor)?.map(|user| user.id);
    let transaction = connection.transaction()?;
    let current = merged(pdf_template_repo::find(&transaction, kind)?, kind)?;
    let version = if current.is_builtin {
        1
    } else {
        current.version + 1
    };
    pdf_template_repo::save(
        &transaction,
        kind,
        input.name.trim(),
        input.paper_width_mm,
        input.paper_height_mm,
        &input.template_json,
        version,
        actor_id,
    )?;
    audit_service::record_in(
        &transaction,
        "pdf_template.saved",
        "pdf_template",
        Some(kind),
        &format!("Saved '{}' template (v{version})", input.name.trim()),
        Some(actor),
    )?;
    transaction.commit()?;
    get(db_path, kind)
}

pub fn reset_to_builtin(db_path: &Path, kind: &str, actor: &str) -> Result<PdfTemplate, AppError> {
    metadata(kind)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    pdf_template_repo::delete(&transaction, kind)?;
    audit_service::record_in(
        &transaction,
        "pdf_template.reset",
        "pdf_template",
        Some(kind),
        &format!("Reset '{kind}' to its built-in template"),
        Some(actor),
    )?;
    transaction.commit()?;
    get(db_path, kind)
}
