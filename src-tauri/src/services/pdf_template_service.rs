use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::Connection;

use crate::db;
use crate::db::repositories::{pdf_template_repo, settings_repo, user_repo};
use crate::errors::AppError;
use crate::models::pdf_template::{
    CreatePdfTemplate, DuplicatePdfTemplate, PdfTemplate, SavePdfTemplate,
};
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

fn builtin_json_for(kind: &str) -> Result<&'static str, AppError> {
    builtin_json(kind).ok_or_else(|| AppError::NotFound(format!("pdf template {kind}")))
}

/// Seeds one built-in row per `KINDS` entry the first time it is touched.
/// Idempotent: a kind that already has any row (built-in or not) is skipped.
fn ensure_builtin_rows(connection: &Connection) -> Result<(), AppError> {
    for (kind, name, width, height) in KINDS {
        if !pdf_template_repo::any_for_kind(connection, kind)? {
            pdf_template_repo::insert(
                connection,
                kind,
                name,
                width,
                height,
                builtin_json_for(kind)?,
                true,
                true,
                1,
                None,
            )?;
        }
    }
    Ok(())
}

/// The built-in row for `kind` (not necessarily the active one — an admin may
/// have activated a custom template instead).
fn find_builtin(connection: &Connection, kind: &str) -> Result<Option<PdfTemplate>, AppError> {
    Ok(pdf_template_repo::all(connection)?
        .into_iter()
        .find(|row| row.kind == kind && row.is_builtin))
}

fn validate_fields(
    name: &str,
    paper_width_mm: f64,
    paper_height_mm: f64,
    template_json: &str,
) -> Result<(), AppError> {
    if name.trim().is_empty() {
        return Err(AppError::Validation("name is required".into()));
    }
    if !paper_width_mm.is_finite() || paper_width_mm <= 0.0 {
        return Err(AppError::Validation("paper width must be positive".into()));
    }
    if !paper_height_mm.is_finite() || paper_height_mm <= 0.0 {
        return Err(AppError::Validation("paper height must be positive".into()));
    }
    let value: serde_json::Value = serde_json::from_str(template_json)
        .map_err(|error| AppError::Validation(format!("invalid template JSON: {error}")))?;
    if !value.is_object() || value.get("schemas").is_none() || value.get("basePdf").is_none() {
        return Err(AppError::Validation(
            "template JSON must contain basePdf and schemas".into(),
        ));
    }
    Ok(())
}

fn validate(input: &SavePdfTemplate) -> Result<(), AppError> {
    validate_fields(
        &input.name,
        input.paper_width_mm,
        input.paper_height_mm,
        &input.template_json,
    )
}

pub fn list(db_path: &Path) -> Result<Vec<PdfTemplate>, AppError> {
    let connection = db::open(db_path)?;
    ensure_builtin_rows(&connection)?;
    pdf_template_repo::all(&connection)
}

pub fn get_template(db_path: &Path, id: i64) -> Result<PdfTemplate, AppError> {
    let connection = db::open(db_path)?;
    ensure_builtin_rows(&connection)?;
    pdf_template_repo::find_by_id(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("pdf template {id}")))
}

pub fn get_active_template(db_path: &Path, kind: &str) -> Result<PdfTemplate, AppError> {
    metadata(kind)?;
    let connection = db::open(db_path)?;
    ensure_builtin_rows(&connection)?;
    let mut template = pdf_template_repo::find_active(&connection, kind)?
        .ok_or_else(|| AppError::NotFound(format!("pdf template {kind}")))?;
    template.credit = crate::services::branding_service::credit_for_kind(db_path, kind)?;
    Ok(template)
}

pub fn create_template(
    db_path: &Path,
    input: CreatePdfTemplate,
    actor: &str,
) -> Result<PdfTemplate, AppError> {
    metadata(&input.kind)?;
    validate_fields(
        &input.name,
        input.paper_width_mm,
        input.paper_height_mm,
        &input.template_json,
    )?;
    let mut connection = db::open(db_path)?;
    let actor_id = user_repo::find_by_username(&connection, actor)?.map(|user| user.id);
    let transaction = connection.transaction()?;
    let id = pdf_template_repo::insert(
        &transaction,
        &input.kind,
        input.name.trim(),
        input.paper_width_mm,
        input.paper_height_mm,
        &input.template_json,
        false,
        false,
        1,
        actor_id,
    )?;
    audit_service::record_in(
        &transaction,
        "pdf_template.created",
        "pdf_template",
        Some(&id.to_string()),
        &format!(
            "Created '{}' template for {}",
            input.name.trim(),
            input.kind
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    get_template(db_path, id)
}

pub fn update_template(
    db_path: &Path,
    id: i64,
    input: SavePdfTemplate,
    actor: &str,
) -> Result<PdfTemplate, AppError> {
    validate(&input)?;
    let mut connection = db::open(db_path)?;
    ensure_builtin_rows(&connection)?;
    let current = pdf_template_repo::find_by_id(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("pdf template {id}")))?;
    let actor_id = user_repo::find_by_username(&connection, actor)?.map(|user| user.id);
    let version = current.version + 1;
    let transaction = connection.transaction()?;
    pdf_template_repo::update_content(
        &transaction,
        id,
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
        Some(&id.to_string()),
        &format!("Saved '{}' template (v{version})", input.name.trim()),
        Some(actor),
    )?;
    transaction.commit()?;
    get_template(db_path, id)
}

pub fn duplicate_template(
    db_path: &Path,
    id: i64,
    input: DuplicatePdfTemplate,
    actor: &str,
) -> Result<PdfTemplate, AppError> {
    let new_name = input.new_name.trim();
    if new_name.is_empty() {
        return Err(AppError::Validation("name is required".into()));
    }
    let mut connection = db::open(db_path)?;
    ensure_builtin_rows(&connection)?;
    let source = pdf_template_repo::find_by_id(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("pdf template {id}")))?;
    let actor_id = user_repo::find_by_username(&connection, actor)?.map(|user| user.id);
    let transaction = connection.transaction()?;
    let new_id = pdf_template_repo::insert(
        &transaction,
        &source.kind,
        new_name,
        source.paper_width_mm,
        source.paper_height_mm,
        &source.template_json,
        false,
        false,
        1,
        actor_id,
    )?;
    audit_service::record_in(
        &transaction,
        "pdf_template.duplicated",
        "pdf_template",
        Some(&new_id.to_string()),
        &format!("Duplicated template #{id} as '{new_name}'"),
        Some(actor),
    )?;
    transaction.commit()?;
    get_template(db_path, new_id)
}

pub fn delete_template(db_path: &Path, id: i64, actor: &str) -> Result<(), AppError> {
    let mut connection = db::open(db_path)?;
    let row = pdf_template_repo::find_by_id(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("pdf template {id}")))?;
    if row.is_builtin {
        return Err(AppError::Domain {
            code: "TEMPLATE_IS_BUILTIN",
            message: "Built-in templates cannot be deleted".into(),
        });
    }
    if row.is_active {
        return Err(AppError::Domain {
            code: "CANNOT_DELETE_ACTIVE",
            message: "Activate another template for this kind before deleting this one".into(),
        });
    }
    let transaction = connection.transaction()?;
    pdf_template_repo::delete(&transaction, id)?;
    audit_service::record_in(
        &transaction,
        "pdf_template.deleted",
        "pdf_template",
        Some(&id.to_string()),
        &format!("Deleted '{}' template", row.name),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(())
}

pub fn set_active_template(db_path: &Path, id: i64, actor: &str) -> Result<PdfTemplate, AppError> {
    let mut connection = db::open(db_path)?;
    let row = pdf_template_repo::find_by_id(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("pdf template {id}")))?;
    let transaction = connection.transaction()?;
    pdf_template_repo::set_active(&transaction, id, &row.kind)?;
    audit_service::record_in(
        &transaction,
        "pdf_template.activated",
        "pdf_template",
        Some(&id.to_string()),
        &format!("Activated '{}' for {}", row.name, row.kind),
        Some(actor),
    )?;
    transaction.commit()?;
    get_template(db_path, id)
}

pub fn reset_template_to_builtin(
    db_path: &Path,
    id: i64,
    actor: &str,
) -> Result<PdfTemplate, AppError> {
    let mut connection = db::open(db_path)?;
    let row = pdf_template_repo::find_by_id(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("pdf template {id}")))?;
    if !row.is_builtin {
        return Err(AppError::Domain {
            code: "TEMPLATE_NOT_BUILTIN",
            message: "Only built-in templates can be reset".into(),
        });
    }
    let (name, width, height) = metadata(&row.kind)?;
    let json = builtin_json_for(&row.kind)?;
    let actor_id = user_repo::find_by_username(&connection, actor)?.map(|user| user.id);
    let version = row.version + 1;
    let transaction = connection.transaction()?;
    pdf_template_repo::update_content(&transaction, id, name, width, height, json, version, actor_id)?;
    audit_service::record_in(
        &transaction,
        "pdf_template.reset",
        "pdf_template",
        Some(&id.to_string()),
        &format!("Reset '{}' to its built-in template", row.kind),
        Some(actor),
    )?;
    transaction.commit()?;
    get_template(db_path, id)
}

#[allow(clippy::too_many_arguments)]
pub fn import_template_json(
    db_path: &Path,
    kind: &str,
    name: &str,
    paper_width_mm: f64,
    paper_height_mm: f64,
    template_json: &str,
    actor: &str,
) -> Result<PdfTemplate, AppError> {
    metadata(kind)?;
    validate_fields(name, paper_width_mm, paper_height_mm, template_json)?;
    let mut connection = db::open(db_path)?;
    let actor_id = user_repo::find_by_username(&connection, actor)?.map(|user| user.id);
    let transaction = connection.transaction()?;
    let id = pdf_template_repo::insert(
        &transaction,
        kind,
        name.trim(),
        paper_width_mm,
        paper_height_mm,
        template_json,
        false,
        false,
        1,
        actor_id,
    )?;
    audit_service::record_in(
        &transaction,
        "pdf_template.imported",
        "pdf_template",
        Some(&id.to_string()),
        &format!("Imported '{}' template for {kind}", name.trim()),
        Some(actor),
    )?;
    transaction.commit()?;
    get_template(db_path, id)
}

pub fn export_template_json(db_path: &Path, id: i64) -> Result<String, AppError> {
    Ok(get_template(db_path, id)?.template_json)
}

/// Re-reads source JSON into every built-in row (never a custom one). Returns
/// the count reset.
pub fn reload_builtin_templates(db_path: &Path, actor: &str) -> Result<usize, AppError> {
    let mut connection = db::open(db_path)?;
    ensure_builtin_rows(&connection)?;
    let actor_id = user_repo::find_by_username(&connection, actor)?.map(|user| user.id);
    let builtins: Vec<PdfTemplate> = pdf_template_repo::all(&connection)?
        .into_iter()
        .filter(|row| row.is_builtin)
        .collect();
    let transaction = connection.transaction()?;
    let mut count = 0usize;
    for row in &builtins {
        let (name, width, height) = metadata(&row.kind)?;
        let json = builtin_json_for(&row.kind)?;
        pdf_template_repo::update_content(
            &transaction,
            row.id,
            name,
            width,
            height,
            json,
            row.version + 1,
            actor_id,
        )?;
        count += 1;
    }
    audit_service::record_in(
        &transaction,
        "pdf_template.builtins_reloaded",
        "pdf_template",
        None,
        &format!("Reloaded {count} built-in template(s) from source"),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(count)
}

// --- Compatibility wrappers (removed in Task 4 together with their last
// callers in commands/pdf.rs and server/dispatch.rs). ---

pub fn get(db_path: &Path, kind: &str) -> Result<PdfTemplate, AppError> {
    get_active_template(db_path, kind)
}

pub fn save(
    db_path: &Path,
    kind: &str,
    input: SavePdfTemplate,
    actor: &str,
) -> Result<PdfTemplate, AppError> {
    let active = get_active_template(db_path, kind)?;
    update_template(db_path, active.id, input, actor)
}

pub fn reset_to_builtin(db_path: &Path, kind: &str, actor: &str) -> Result<PdfTemplate, AppError> {
    let connection = db::open(db_path)?;
    ensure_builtin_rows(&connection)?;
    let builtin = find_builtin(&connection, kind)?
        .ok_or_else(|| AppError::NotFound(format!("pdf template {kind}")))?;
    drop(connection);
    reset_template_to_builtin(db_path, builtin.id, actor)
}
