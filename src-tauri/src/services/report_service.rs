mod lab_table;
mod shift_history;
mod labels;

pub use shift_history::shift_history_report;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate};

use crate::db::{
    self,
    repositories::{
        dashboard_repo, lab_repo, payment_repo, prescription_repo, print_request_repo,
        report_repo, salary_payment_repo, shift_repo, staff_repo, visit_repo,
    },
};
use crate::errors::AppError;
use crate::models::payment::{MethodTotals, METHODS};
use crate::models::report::{DateRange, PayslipInput};
use crate::models::settings::{normalize_invoice_format, INVOICE_FORMAT_HALF_A4};
use crate::models::visit::VisitCharge;
use crate::reports::pdf::{format_pkr, PdfReport};
use crate::services::{
    consultation_service, daily_record_service, print_request_service, salary_service,
    settings_service,
};

use labels::{category_label, local_stamp};
use lab_table::write_lab_table;

/// A4 report on letterhead: page 1 keeps the 55 mm reserve blank unless
/// `print.show_hospital_header` is on (plain paper). A5 is not on letterhead,
/// so it carries the hospital name in 8 pt gray (docs/pdf-design-system.md).
pub(crate) fn branded(
    db_path: &Path,
    document_title: &str,
    report_title: &str,
) -> Result<PdfReport, AppError> {
    branded_sized(db_path, document_title, report_title, false, false)
}

/// `branded` with the hospital header forced on (a per-document setting).
pub(crate) fn branded_with_header(
    db_path: &Path,
    document_title: &str,
    report_title: &str,
    header: bool,
) -> Result<PdfReport, AppError> {
    branded_sized(db_path, document_title, report_title, false, header)
}

fn branded_sized(
    db_path: &Path,
    document_title: &str,
    report_title: &str,
    half_a4: bool,
    force_header: bool,
) -> Result<PdfReport, AppError> {
    let settings: HashMap<String, String> = settings_service::all(db_path)?.into_iter().collect();
    let value = |key: &str| settings.get(key).map(String::as_str);
    let hospital = value("hospital.name")
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("Bismi Complex Hospital");
    let mut pdf = if half_a4 {
        PdfReport::new_half_a4(document_title)?
    } else {
        PdfReport::new(document_title)?
    };
    let header = force_header
        || value("print.show_hospital_header").is_some_and(|v| v.eq_ignore_ascii_case("true"));
    if half_a4 {
        pdf.hospital_line(hospital);
    } else if header {
        let contact = [
            value("hospital.phone").filter(|v| !v.trim().is_empty()).map(|v| format!("Phone: {v}")),
            value("hospital.reg_no").filter(|v| !v.trim().is_empty()).map(|v| format!("Reg No: {v}")),
            value("hospital.gst_no").filter(|v| !v.trim().is_empty()).map(|v| format!("GST: {v}")),
        ];
        let contact: Vec<String> = contact.into_iter().flatten().collect();
        pdf.letterhead(
            hospital,
            &[value("hospital.address").unwrap_or("").to_owned(), contact.join("  ·  ")],
        );
    }
    let credit = crate::services::branding_service::format_credit(
        value("branding.credit_enabled").is_none_or(|v| v.trim().eq_ignore_ascii_case("true")),
        value("branding.credit_format"),
        value("branding.credit_username").unwrap_or(""),
        value("branding.credit_website").unwrap_or(""),
    );
    pdf.set_credit(credit);
    pdf.title(report_title);
    Ok(pdf)
}

pub fn shift_report(db_path: &Path, shift_id: i64) -> Result<PathBuf, AppError> {
    shift_report_in(db_path, shift_id, None)
}

fn shift_report_in(
    db_path: &Path,
    shift_id: i64,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    if shift_id <= 0 {
        return Err(AppError::Validation("shiftId must be positive".into()));
    }
    let connection = db::open(db_path)?;
    let shift = shift_repo::find_by_id(&connection, shift_id)?
        .ok_or_else(|| AppError::NotFound(format!("shift {shift_id}")))?;

    let (visits, completed, revenue, cash) = report_repo::shift_totals(&connection, shift_id)?;
    let linked_expenses = report_repo::expenses_for_shift(&connection, shift_id)?;
    let expenses: i64 = linked_expenses.iter().map(|item| item.amount_paise).sum();
    let visit_rows: Vec<Vec<String>> = visit_repo::list_for_shift(&connection, shift_id)?
        .iter()
        .map(|visit| {
            vec![
                visit.id.to_string(),
                visit.patient_name.clone(),
                visit.doctor_name.clone().unwrap_or_else(|| "—".into()),
                visit.status.clone(),
                format_pkr(visit.total_paise),
            ]
        })
        .collect();
    let expense_rows: Vec<Vec<String>> = linked_expenses
        .iter()
        .map(|expense| {
            vec![
                expense.spent_on.clone(),
                expense.category.clone(),
                expense.description.clone(),
                format_pkr(expense.amount_paise),
            ]
        })
        .collect();

    let mut pdf = branded(
        db_path,
        "Bismi Complex - Shift Report",
        "Shift close report",
    )?;
    pdf.key_value(
        "Shift",
        &format!(
            "#{} · {} · {}",
            shift.id, shift.shift_type, shift.business_date
        ),
    );
    pdf.key_value("Opened at", &local_stamp(&shift.opened_at));
    pdf.key_value("Opened by", shift.opened_by.as_deref().unwrap_or("—"));
    pdf.key_value(
        "Closed at",
        &shift.closed_at.as_deref().map(local_stamp).unwrap_or_else(|| "still open".into()),
    );
    pdf.key_value("Closed by", shift.closed_by.as_deref().unwrap_or("—"));

    pdf.section("Cash reconciliation");
    pdf.money_row("Opening cash", shift.opening_cash_paise);
    pdf.money_row("Cash collected", cash);
    pdf.money_row("Expenses on this shift", expenses);
    let expected = shift
        .closing_cash_expected_paise
        .unwrap_or(shift.opening_cash_paise + cash - expenses);
    pdf.money_row("Expected closing cash", expected);
    match shift.closing_cash_actual_paise {
        Some(actual) => {
            pdf.money_row("Actual closing cash", actual);
            pdf.money_row("Variance", actual - expected);
        }
        None => pdf.paragraph("Actual closing cash: not recorded yet."),
    }

    pdf.section("Receipts by method");
    receipts_table(
        &mut pdf,
        &payment_repo::totals_for_shift(&connection, shift_id)?,
    );

    pdf.section("Summary");
    pdf.key_value("Visits", &visits.to_string());
    pdf.key_value("Completed visits", &completed.to_string());
    pdf.money_row("Revenue", revenue);
    pdf.money_row("Net after shift expenses", revenue - expenses);

    pdf.section("Visits");
    pdf.table(
        &["ID", "Patient", "Doctor", "Status", "Total"],
        &visit_rows,
        &[1.0, 3.0, 3.0, 2.0, 2.0],
    );

    pdf.section("Expenses linked to this shift");
    pdf.table(
        &["Date", "Category", "Description", "Amount"],
        &expense_rows,
        &[2.0, 2.0, 5.0, 2.0],
    );
    finish_in(pdf, "shift_close", output_dir)
}

/// Generates the printed invoice for a completed visit. Invoice numbers are
/// assigned once at completion, so this never regenerates a number.
pub fn invoice_pdf(db_path: &Path, visit_id: i64) -> Result<PathBuf, AppError> {
    finish_in(build_invoice(db_path, visit_id, false)?, "invoice", None)
}

/// Configured invoice paper format. Callers may still pass an explicit format.
pub fn invoice_format(db_path: &Path) -> Result<String, AppError> {
    let settings: HashMap<String, String> = settings_service::all(db_path)?.into_iter().collect();
    Ok(normalize_invoice_format(
        settings.get("print.invoice_format").map(String::as_str),
    ))
}

/// Generates either the 80mm receipt or the half-A4 invoice sheet. Both builders
/// live in Rust; LAN clients only receive the resulting bytes.
pub fn invoice_document(
    db_path: &Path,
    visit_id: i64,
    format: Option<&str>,
) -> Result<PathBuf, AppError> {
    let format = normalize_invoice_format(format.or(Some(&invoice_format(db_path)?)));
    let half_a4 = format == INVOICE_FORMAT_HALF_A4;
    let pdf = build_invoice(db_path, visit_id, half_a4)?;
    let prefix = if half_a4 {
        "invoice_a5"
    } else {
        "invoice_80mm"
    };
    finish_in(pdf, prefix, None)
}

pub fn invoice_document_bytes(
    db_path: &Path,
    visit_id: i64,
    format: Option<&str>,
) -> Result<Vec<u8>, AppError> {
    let format = normalize_invoice_format(format.or(Some(&invoice_format(db_path)?)));
    build_invoice(db_path, visit_id, format == INVOICE_FORMAT_HALF_A4)?.into_bytes()
}

fn build_invoice(db_path: &Path, visit_id: i64, half_a4: bool) -> Result<PdfReport, AppError> {
    if visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    let connection = db::open(db_path)?;
    let detail = visit_repo::find_detail(&connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let invoice_number =
        detail
            .visit
            .invoice_number
            .as_deref()
            .ok_or_else(|| AppError::Domain {
                code: "INVOICE_NOT_ISSUED",
                message: "Invoice is assigned when the visit is completed".into(),
            })?;

    let title = format!("Invoice {invoice_number}");
    let mut pdf = branded_sized(db_path, &title, "Invoice", half_a4, false)?;
    pdf.summary_card(&[
        ("Invoice No", invoice_number.to_owned()),
        (
            "Issued",
            detail
                .visit
                .invoice_generated_at
                .as_deref()
                .unwrap_or("—")
                .to_owned(),
        ),
        ("Patient", detail.visit.patient_name.clone()),
        (
            "Doctor",
            detail
                .visit
                .doctor_name
                .as_deref()
                .unwrap_or("—")
                .to_owned(),
        ),
        (
            "Visit",
            format!("#{} · {}", detail.visit.id, local_stamp(&detail.visit.created_at)),
        ),
    ]);

    pdf.section("Charges");
    let rows: Vec<Vec<String>> = detail
        .charges
        .iter()
        .map(|charge| {
            vec![
                category_label(&charge.category),
                charge.description.clone(),
                charge.payment_label(),
                format_pkr(charge.amount_paise),
            ]
        })
        .collect();
    pdf.table(
        &["Category", "Description", "Payment", "Amount"],
        &rows,
        &[2.0, 5.0, 2.0, 2.0],
    );
    pdf.money_row("Total", detail.visit.total_paise);
    let due = balance_rows(&mut pdf, &detail.charges);
    if due > 0 {
        pdf.status_badge(&format!("DUE {}", format_pkr(due)), false);
    } else {
        pdf.status_badge("PAID", true);
    }
    pdf.signature_lines();
    Ok(pdf)
}

/// One print-ready document per visit: prescription, then laboratory report,
/// then invoice. Readiness is derived from the consultation sign-off and every
/// non-refused lab item; no state is changed here.
pub fn print_packet(db_path: &Path, visit_id: i64) -> Result<PathBuf, AppError> {
    print_packet_in(db_path, visit_id, None)
}

fn print_packet_in(
    db_path: &Path,
    visit_id: i64,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let pdf = build_print_packet(db_path, visit_id)?;
    finish_in(pdf, "print_packet", output_dir)
}

/// Web front door: byte-identical to the desktop packet, no server-side file.
pub fn print_packet_bytes(db_path: &Path, visit_id: i64) -> Result<Vec<u8>, AppError> {
    build_print_packet(db_path, visit_id)?.into_bytes()
}

fn build_print_packet(db_path: &Path, visit_id: i64) -> Result<PdfReport, AppError> {
    if visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    consultation_service::assert_ready(db_path, visit_id)?;
    let connection = db::open(db_path)?;
    let detail = visit_repo::find_detail(&connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let invoice_number =
        detail
            .visit
            .invoice_number
            .as_deref()
            .ok_or_else(|| AppError::Domain {
                code: "INVOICE_NOT_ISSUED",
                message: "Invoice is assigned when the visit is completed".into(),
            })?;

    let title = format!("Print packet - Visit #{visit_id}");
    let mut pdf = branded(db_path, &title, "Consultation print packet")?;
    pdf.key_value("Patient", &detail.visit.patient_name);
    pdf.key_value("Doctor", detail.visit.doctor_name.as_deref().unwrap_or("—"));
    pdf.key_value("Invoice No", invoice_number);
    pdf.key_value(
        "Visit",
        &format!("#{} · {}", detail.visit.id, local_stamp(&detail.visit.created_at)),
    );

    pdf.section("Prescription");
    let prescriptions = prescription_repo::list_for_visit(&connection, visit_id)?;
    if prescriptions.is_empty() {
        pdf.paragraph_wrapped("No prescription recorded.");
    }
    for (index, prescription) in prescriptions.iter().enumerate() {
        pdf.key_value(
            &format!("Prescription {}", index + 1),
            &format!(
                "{} · {}",
                prescription
                    .prescription
                    .doctor_name
                    .as_deref()
                    .unwrap_or("—"),
                local_stamp(&prescription.prescription.created_at)
            ),
        );
        pdf.key_value_wrapped(
            "Complaints",
            prescription
                .prescription
                .complaints
                .as_deref()
                .unwrap_or("—"),
        );
        pdf.key_value_wrapped(
            "Diagnosis",
            prescription
                .prescription
                .diagnosis
                .as_deref()
                .unwrap_or("—"),
        );
        pdf.key_value_wrapped(
            "Advice",
            prescription.prescription.advice.as_deref().unwrap_or("—"),
        );
        if let Some(follow_up) = follow_up_label(prescription.prescription.follow_up_on.as_deref())
        {
            pdf.key_value("Follow-up", &follow_up);
        }
        let rows: Vec<Vec<String>> = prescription
            .items
            .iter()
            .map(|item| {
                vec![
                    item.medicine_name.clone(),
                    item.dosage.clone().unwrap_or_else(|| "—".into()),
                    item.frequency.clone().unwrap_or_else(|| "—".into()),
                    item.duration_days
                        .map(|days| days.to_string())
                        .unwrap_or_else(|| "—".into()),
                    item.instructions.clone().unwrap_or_else(|| "—".into()),
                ]
            })
            .collect();
        pdf.table(
            &["Medicine", "Dosage", "Frequency", "Days", "Instructions"],
            &rows,
            &[3.0, 2.0, 2.0, 1.0, 4.0],
        );
    }

    pdf.section("Laboratory report");
    // Cancelled orders are excluded from readiness, so exclude them here too.
    let orders: Vec<_> = lab_repo::list_visit_orders(&connection, visit_id)?
        .into_iter()
        .filter(|order| order.status != "cancelled")
        .collect();
    if orders.is_empty() {
        pdf.paragraph("No active laboratory tests ordered.");
    }
    for mut order in orders {
        pdf.key_value("Order", &format!("#{} · {}", order.id, local_stamp(&order.ordered_at)));
        write_lab_table(&mut pdf, &connection, &mut order)?;
    }

    pdf.section("Invoice");
    pdf.key_value("Invoice No", invoice_number);
    pdf.key_value(
        "Issued",
        detail.visit.invoice_generated_at.as_deref().unwrap_or("—"),
    );
    let rows: Vec<Vec<String>> = detail
        .charges
        .iter()
        .map(|charge| {
            vec![
                category_label(&charge.category),
                charge.description.clone(),
                charge.payment_label(),
                format_pkr(charge.amount_paise),
            ]
        })
        .collect();
    pdf.table(
        &["Category", "Description", "Payment", "Amount"],
        &rows,
        &[2.0, 5.0, 2.0, 2.0],
    );
    pdf.money_row("Total", detail.visit.total_paise);
    balance_rows(&mut pdf, &detail.charges);
    pdf.signature_lines();
    Ok(pdf)
}

/// Prints paid and balance under an invoice total; returns the balance.
fn balance_rows(pdf: &mut PdfReport, charges: &[VisitCharge]) -> i64 {
    let due: i64 = charges.iter().map(|charge| charge.balance_paise).sum();
    pdf.money_row("Paid", charges.iter().map(|charge| charge.paid_paise).sum());
    pdf.money_total("Balance due", due);
    due
}

/// Bytes for one released print-request job. The browser cannot open a
/// server-local path, so the reception inbox downloads these directly.
/// Prescription and lab-report sheets never carry charges or invoice totals.
pub fn print_request_pdf(db_path: &Path, request_id: i64) -> Result<PathBuf, AppError> {
    save_print_request_bytes(&print_request_bytes(db_path, request_id)?)
}

pub fn save_print_request_bytes(bytes: &[u8]) -> Result<PathBuf, AppError> {
    let path = output_path("print_request")?;
    std::fs::write(&path, bytes)?;
    Ok(path)
}

pub fn print_request_bytes(db_path: &Path, request_id: i64) -> Result<Vec<u8>, AppError> {
    let connection = db::open(db_path)?;
    let request = print_request_repo::get(&connection, request_id)?
        .ok_or_else(|| AppError::NotFound(format!("Print request {request_id}")))?;
    print_request_service::ensure_printable(&request)?;
    match request.kind.as_str() {
        "prescription" => Ok(build_prescription(db_path, request.visit_id)?.into_bytes()?),
        "lab_report" => {
            Ok(build_lab_report(db_path, request.visit_id, request.lab_order_id)?.into_bytes()?)
        }
        "invoice" => Ok(build_invoice(db_path, request.visit_id, false)?.into_bytes()?),
        "packet" => Ok(build_print_packet(db_path, request.visit_id)?.into_bytes()?),
        "billing_handoff" => Err(AppError::Validation(
            "Billing handoffs are opened as visits, not printed as PDFs".into(),
        )),
        other => Err(AppError::Validation(format!("Unknown print kind: {other}"))),
    }
}

/// "2025-11-28" → "28 Nov 2025". `None` when no follow-up was booked, so the
/// prescription prints no "Follow-up:" line at all.
fn follow_up_label(follow_up_on: Option<&str>) -> Option<String> {
    let raw = follow_up_on
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    Some(
        chrono::NaiveDate::parse_from_str(raw, "%Y-%m-%d")
            .map(|date| date.format("%d-%b-%Y").to_string())
            .unwrap_or_else(|_| raw.to_owned()),
    )
}

fn build_prescription(db_path: &Path, visit_id: i64) -> Result<PdfReport, AppError> {
    let connection = db::open(db_path)?;
    let visit = visit_repo::find_summary(&connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let mut pdf = branded(
        db_path,
        &format!("Prescription - Visit #{visit_id}"),
        "Prescription",
    )?;
    pdf.summary_card(&[
        ("Patient", visit.patient_name.clone()),
        (
            "Doctor",
            visit.doctor_name.as_deref().unwrap_or("—").to_owned(),
        ),
        ("Visit", format!("#{} · {}", visit.id, local_stamp(&visit.created_at))),
    ]);
    if let Some(line) = crate::services::opd_vitals_service::print::for_prescription(&connection, visit_id)? {
        pdf.note(&line);
    }
    let prescriptions = prescription_repo::list_for_visit(&connection, visit_id)?;
    let names: Vec<String> = prescriptions
        .iter()
        .flat_map(|p| p.items.iter().map(|item| item.medicine_name.clone()))
        .collect();
    let follow_up = prescriptions.first().and_then(|p| p.prescription.follow_up_on.clone());
    let obstetrics = crate::services::gynec_service::prescription::for_prescription(
        &connection,
        visit.patient_id,
        visit_id,
        &names,
        follow_up.as_deref(),
    )?;
    if let Some(ob) = &obstetrics {
        let gestation = ob.gestation.as_deref().unwrap_or("—");
        pdf.key_value("Gravida/Para", &ob.obstetric_code);
        pdf.key_value("Gestation", &format!("{gestation} · EDD {}", ob.edd.as_deref().unwrap_or("—")));
    }
    if prescriptions.is_empty() {
        pdf.section("Note");
        pdf.paragraph_wrapped("No prescription recorded.");
    }
    for (index, prescription) in prescriptions.iter().enumerate() {
        let p = &prescription.prescription;
        let heading = if prescriptions.len() > 1 {
            format!("Prescription {} · {}", index + 1, local_stamp(&p.created_at))
        } else {
            "Clinical notes".to_owned()
        };
        pdf.section(&heading);
        pdf.key_value("Complaints", p.complaints.as_deref().unwrap_or("—"));
        pdf.key_value("Diagnosis", p.diagnosis.as_deref().unwrap_or("—"));
        pdf.key_value("Advice", p.advice.as_deref().unwrap_or("—"));
        pdf.section("Medicines");
        let rows: Vec<Vec<String>> = prescription
            .items
            .iter()
            .enumerate()
            .map(|(number, item)| {
                vec![
                    (number + 1).to_string(),
                    item.medicine_name.clone(),
                    item.dosage.clone().unwrap_or_else(|| "—".into()),
                    item.frequency.clone().unwrap_or_else(|| "—".into()),
                    item.duration_days.map(|d| format!("{d} days")).unwrap_or_else(|| "—".into()),
                    item.instructions.clone().unwrap_or_default(),
                ]
            })
            .collect();
        pdf.table(
            &["#", "Medicine", "Dosage", "Frequency", "Duration", "Notes"],
            &rows,
            &[0.6, 4.0, 1.6, 1.8, 1.4, 3.0],
        );
        if let Some(follow_up) = follow_up_label(p.follow_up_on.as_deref()) {
            pdf.callout("Follow-up", &[follow_up]);
        }
    }
    let advised = crate::services::opd_vitals_service::print::advised_tests(&connection, visit_id)?;
    if !advised.is_empty() {
        pdf.section("Investigations advised");
        for name in &advised {
            pdf.paragraph_wrapped(&format!("•  {name}"));
        }
    }
    if let Some(ob) = &obstetrics {
        let mut lines: Vec<String> = ob.pregnancy_cautions.clone();
        if let Some(next) = follow_up_label(ob.next_anc_on.as_deref()) {
            lines.push(format!("Next ANC visit: {next}"));
        }
        if let Some(scan) = &ob.ultrasound_advised {
            lines.push(format!("Ultrasound advised: {scan}"));
        }
        if !lines.is_empty() {
            pdf.callout("Pregnancy cautions", &lines);
        }
    }
    let (name, role) = doctor_signature(&connection, visit.doctor_id, visit.doctor_name.as_deref())?;
    pdf.signature(&name, &role);
    Ok(pdf)
}

/// Name and PMDC number (or specialty) under a doctor's signature line.
pub(crate) fn doctor_signature(
    connection: &rusqlite::Connection,
    doctor_id: Option<i64>,
    fallback_name: Option<&str>,
) -> Result<(String, String), AppError> {
    let doctor = match doctor_id {
        Some(id) => crate::db::repositories::doctor_repo::find_by_id(connection, id)?,
        None => None,
    };
    let name = doctor
        .as_ref()
        .map(|d| d.name.clone())
        .or_else(|| fallback_name.map(str::to_owned))
        .unwrap_or_default();
    let pmdc = doctor.as_ref().and_then(|d| d.pmdc_number.clone()).filter(|v| !v.trim().is_empty());
    let specialty = doctor.as_ref().and_then(|d| d.specialty.clone()).filter(|v| !v.trim().is_empty());
    let role = match (pmdc, specialty) {
        (Some(pmdc), _) => format!("PMDC {pmdc}"),
        (None, Some(specialty)) => specialty,
        (None, None) => "Doctor".to_owned(),
    };
    Ok((name, role))
}

fn build_lab_report(
    db_path: &Path,
    visit_id: i64,
    lab_order_id: Option<i64>,
) -> Result<PdfReport, AppError> {
    let connection = db::open(db_path)?;
    let visit = visit_repo::find_summary(&connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let orders: Vec<_> = match lab_order_id {
        Some(id) => lab_repo::find_order(&connection, id)?.into_iter().collect(),
        None => lab_repo::list_visit_orders(&connection, visit_id)?
            .into_iter()
            .filter(|order| order.status != "cancelled")
            .collect(),
    };
    if orders.is_empty() {
        return Err(AppError::NotFound("lab report has no active order".into()));
    }
    let mut pdf = branded(
        db_path,
        &format!("Lab report - Visit #{visit_id}"),
        "Laboratory report",
    )?;
    pdf.key_value_wrapped("Patient", &visit.patient_name);
    pdf.key_value_wrapped("Doctor", visit.doctor_name.as_deref().unwrap_or("—"));
    pdf.key_value_wrapped("Visit", &format!("#{} · {}", visit.id, local_stamp(&visit.created_at)));
    for mut order in orders {
        if order.visit_id != visit_id {
            return Err(AppError::Validation(
                "lab order belongs to another visit".into(),
            ));
        }
        if order.status == "cancelled" {
            return Err(AppError::Domain {
                code: "PRINT_REQUEST_NOT_APPROVED",
                message: "A cancelled lab order cannot be printed".into(),
            });
        }
        pdf.key_value("Order", &format!("#{} · {}", order.id, local_stamp(&order.ordered_at)));
        write_lab_table(&mut pdf, &connection, &mut order)?;
    }
    pdf.signature_lines();
    Ok(pdf)
}

pub fn daily_report(db_path: &Path, date: &str) -> Result<PathBuf, AppError> {
    daily_report_in(db_path, date, None)
}

fn daily_report_in(
    db_path: &Path,
    date: &str,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let day = parse_date(date)?;
    let date = day.format("%Y-%m-%d").to_string();
    let connection = db::open(db_path)?;

    let (visits, completed, revenue, cash) = dashboard_repo::visit_totals(&connection, &date)?;
    let expenses = dashboard_repo::expenses_on(&connection, &date)?;
    let categories = report_repo::category_split_between(&connection, &date, &date)?;
    let visit_rows = report_rows(&report_repo::visits_between(&connection, &date, &date)?);
    let expense_rows = expense_rows(&report_repo::expenses_between(&connection, &date, &date)?);

    let mut pdf = branded(db_path, "Bismi Complex - Daily Report", "Daily report")?;
    pdf.key_value("Date", &date);
    pdf.section("Summary");
    pdf.key_value("Visits", &visits.to_string());
    pdf.key_value("Completed visits", &completed.to_string());
    pdf.money_row("Revenue", revenue);
    pdf.money_row("Cash collected", cash);
    pdf.money_row("Expenses", expenses);
    pdf.money_row("Net", revenue - expenses);
    pdf.section("Revenue by category");
    pdf.table(
        &["Category", "Amount"],
        &categories
            .iter()
            .map(|(category, amount)| vec![category.clone(), format_pkr(*amount)])
            .collect::<Vec<_>>(),
        &[3.0, 2.0],
    );
    pdf.section("Visits");
    pdf.table(
        &["ID", "Patient", "Doctor", "Status", "Total"],
        &visit_rows,
        &[1.0, 3.0, 3.0, 2.0, 2.0],
    );
    pdf.section("Expenses");
    pdf.table(
        &["Date", "Category", "Description", "Amount"],
        &expense_rows,
        &[2.0, 2.0, 5.0, 2.0],
    );
    finish_in(pdf, "daily", output_dir)
}

pub fn monthly_report(db_path: &Path, month: &str) -> Result<PathBuf, AppError> {
    monthly_report_in(db_path, month, None)
}

fn monthly_report_in(
    db_path: &Path,
    month: &str,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let (start, end) = month_bounds(month)?;
    let connection = db::open(db_path)?;

    let (visits, completed, revenue, cash) =
        report_repo::totals_between(&connection, &start, &end)?;
    let expenses: i64 = report_repo::expenses_between(&connection, &start, &end)?
        .iter()
        .map(|item| item.amount_paise)
        .sum();
    let categories = report_repo::category_split_between(&connection, &start, &end)?;
    let daily_rows: Vec<Vec<String>> = report_repo::daily_between(&connection, &start, &end)?
        .iter()
        .map(|(date, revenue, expenses, visits)| {
            vec![
                date.clone(),
                visits.to_string(),
                format_pkr(*revenue),
                format_pkr(*expenses),
                format_pkr(*revenue - *expenses),
            ]
        })
        .collect();
    let doctor_rows = doctor_table(&report_repo::doctor_rows_between(
        &connection,
        &start,
        &end,
    )?);

    let mut pdf = branded(db_path, "Bismi Complex - Monthly Report", "Monthly report")?;
    pdf.key_value("Period", &format!("{start} to {end}"));
    pdf.section("Summary");
    pdf.key_value("Visits", &visits.to_string());
    pdf.key_value("Completed visits", &completed.to_string());
    pdf.money_row("Revenue", revenue);
    pdf.money_row("Cash collected", cash);
    pdf.money_row("Expenses", expenses);
    pdf.money_row("Net", revenue - expenses);
    pdf.section("Revenue by category");
    pdf.table(
        &["Category", "Amount"],
        &categories
            .iter()
            .map(|(category, amount)| vec![category.clone(), format_pkr(*amount)])
            .collect::<Vec<_>>(),
        &[3.0, 2.0],
    );
    pdf.section("Doctor performance");
    pdf.table(
        &["Doctor", "Visits", "Revenue", "Cash"],
        &doctor_rows,
        &[4.0, 2.0, 3.0, 3.0],
    );
    pdf.section("Daily breakdown");
    pdf.table(
        &["Date", "Visits", "Revenue", "Expenses", "Net"],
        &daily_rows,
        &[2.0, 1.5, 2.5, 2.5, 2.5],
    );
    finish_in(pdf, "monthly", output_dir)
}

pub fn doctor_performance_report(db_path: &Path, range: DateRange) -> Result<PathBuf, AppError> {
    doctor_performance_report_in(db_path, range, None)
}

fn doctor_performance_report_in(
    db_path: &Path,
    range: DateRange,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let (start, end) = validate_range(range)?;
    let connection = db::open(db_path)?;
    let doctor_data = report_repo::doctor_rows_between(&connection, &start, &end)?;
    let rows = doctor_table(&doctor_data);
    let totals: (i64, i64, i64) = doctor_data
        .iter()
        .fold((0, 0, 0), |(visits, revenue, cash), row| {
            (visits + row.1, revenue + row.2, cash + row.3)
        });

    let mut pdf = branded(
        db_path,
        "Bismi Complex - Doctor Performance",
        "Doctor performance",
    )?;
    pdf.key_value("Period", &format!("{start} to {end}"));
    pdf.section("Totals");
    pdf.key_value("Doctor visits", &totals.0.to_string());
    pdf.money_row("Revenue", totals.1);
    pdf.money_row("Cash collected", totals.2);
    pdf.section("By doctor");
    pdf.table(
        &["Doctor", "Visits", "Revenue", "Cash"],
        &rows,
        &[4.0, 2.0, 3.0, 3.0],
    );
    finish_in(pdf, "doctor_performance", output_dir)
}

pub fn expense_report(db_path: &Path, range: DateRange) -> Result<PathBuf, AppError> {
    expense_report_in(db_path, range, None)
}

fn expense_report_in(
    db_path: &Path,
    range: DateRange,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let (start, end) = validate_range(range)?;
    let connection = db::open(db_path)?;
    let expenses = report_repo::expenses_between(&connection, &start, &end)?;
    let total: i64 = expenses.iter().map(|item| item.amount_paise).sum();
    let rows = expense_rows(&expenses);
    let category_rows: Vec<Vec<String>> =
        report_repo::expense_categories_between(&connection, &start, &end)?
            .iter()
            .map(|(category, amount)| vec![category.clone(), format_pkr(*amount)])
            .collect();

    let mut pdf = branded(db_path, "Bismi Complex - Expense Report", "Expense report")?;
    pdf.key_value("Period", &format!("{start} to {end}"));
    pdf.key_value("Entries", &expenses.len().to_string());
    pdf.money_row("Total", total);
    pdf.section("By category");
    pdf.table(&["Category", "Amount"], &category_rows, &[3.0, 2.0]);
    pdf.section("Entries");
    pdf.table(
        &["Date", "Category", "Description", "Amount"],
        &rows,
        &[2.0, 2.0, 5.0, 2.0],
    );
    finish_in(pdf, "expenses", output_dir)
}

pub fn day_book_report(db_path: &Path, date: &str) -> Result<PathBuf, AppError> {
    day_book_report_in(db_path, date, None)
}

fn day_book_report_in(
    db_path: &Path,
    date: &str,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let date = parse_date(date)?.format("%Y-%m-%d").to_string();
    // Snapshot keeps the day-book read-only for finalized days; drafts must be
    // recalculated so a late charge or expense is not printed as a stale total.
    let day = match daily_record_service::snapshot(db_path, &date)? {
        day if day.record.status == "draft" => daily_record_service::detail(db_path, &date)?,
        day => day,
    };
    let record = &day.record;

    let mut pdf = branded(db_path, "Bismi Complex - Day Book", "Day Book")?;
    pdf.key_value("Business date", &date);
    pdf.key_value("Status", &record.status);
    if let Some(name) = record.finalized_by.as_deref() {
        pdf.key_value("Finalized by", name);
    }
    if let Some(at) = record.finalized_at.as_deref() {
        pdf.key_value("Finalized at", at);
    }
    if let Some(reason) = record.reopened_reason.as_deref() {
        pdf.key_value("Reopened reason", reason);
    }

    pdf.section("Cash summary");
    pdf.money_row("Opening balance", record.opening_balance_paise);
    pdf.money_row("Patient payments", day.charge_income_paise);
    pdf.money_row("Other income", day.misc_income_paise);
    pdf.money_row("Total income", record.total_income_paise);
    pdf.money_row("Expenses", record.total_expense_paise);
    pdf.money_row("Payroll", record.total_payroll_paise);
    pdf.money_row("Closing balance", record.closing_balance_paise);
    pdf.note("Opening + income - expenses - payroll = closing. Totals freeze when finalized.");

    pdf.section("Receipts by method");
    receipts_table(&mut pdf, &day.receipts_by_method);

    pdf.section("Shifts");
    pdf.table(
        &["ID", "Shift", "Opened by", "Opening cash", "Status"],
        &day.shifts
            .iter()
            .map(|shift| {
                vec![
                    shift.id.to_string(),
                    shift.shift_type.clone(),
                    shift.opened_by.clone().unwrap_or_else(|| "—".into()),
                    format_pkr(shift.opening_cash_paise),
                    if shift.closed { "Closed" } else { "Open" }.into(),
                ]
            })
            .collect::<Vec<_>>(),
        &[1.0, 2.0, 3.0, 2.5, 2.0],
    );

    pdf.section("Other income");
    pdf.table(
        &["Source", "Description", "Method", "Amount"],
        &day.misc_income
            .iter()
            .map(|income| {
                vec![
                    income.source.clone(),
                    income.description.clone(),
                    income.payment_method.clone(),
                    format_pkr(income.amount_paise),
                ]
            })
            .collect::<Vec<_>>(),
        &[2.0, 4.0, 2.0, 2.0],
    );

    pdf.section("Expenses");
    pdf.table(
        &["Date", "Category", "Description", "Amount"],
        &day.expenses
            .iter()
            .map(|expense| {
                vec![
                    expense.spent_on.clone(),
                    expense.category.clone(),
                    expense.description.clone(),
                    format_pkr(expense.amount_paise),
                ]
            })
            .collect::<Vec<_>>(),
        &[2.0, 2.0, 5.0, 2.0],
    );

    pdf.section("Payroll");
    pdf.table(
        &["Staff", "Month", "Method", "Amount"],
        &day.payroll
            .iter()
            .map(|payment| {
                vec![
                    payment.staff_name.clone(),
                    payment.month.clone(),
                    payment.payment_method.clone(),
                    format_pkr(payment.amount_paise),
                ]
            })
            .collect::<Vec<_>>(),
        &[4.0, 2.0, 2.0, 2.0],
    );

    if let Some(notes) = record.notes.as_deref() {
        pdf.section("Day notes");
        pdf.paragraph(notes);
    }
    pdf.section("Signatures");
    pdf.signature_lines();
    finish_in(pdf, "day_book", output_dir)
}

pub fn payslip_report(db_path: &Path, input: PayslipInput) -> Result<PathBuf, AppError> {
    payslip_report_in(db_path, input, None)
}

fn payslip_report_in(
    db_path: &Path,
    input: PayslipInput,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    salary_service::validate_month(&input.month)?;
    if input.staff_id <= 0 {
        return Err(AppError::Validation("staffId must be positive".into()));
    }
    let connection = db::open(db_path)?;
    let staff = staff_repo::find_by_id(&connection, input.staff_id)?
        .ok_or_else(|| AppError::NotFound(format!("staff {}", input.staff_id)))?;
    let payment =
        salary_payment_repo::by_staff_and_month(&connection, input.staff_id, &input.month)?
            .ok_or_else(|| {
                AppError::NotFound(format!("{} payment for {}", input.month, staff.name))
            })?;

    let mut pdf = branded(db_path, "Bismi Complex - Payslip", "Payslip")?;
    pdf.summary_card(&[
        ("Staff", staff.name.clone()),
        ("Role", staff.role.replace('_', " ")),
        ("Month", month_label(&payment.month)),
        ("Paid on", payment.paid_on.clone()),
        ("Method", payment.payment_method.replace('_', " ")),
    ]);
    pdf.section("Salary");
    pdf.money_row("Monthly salary", staff.monthly_salary_paise);
    pdf.money_total("Net pay", payment.amount_paise);
    if let Some(notes) = payment.notes.as_deref() {
        pdf.section("Notes");
        pdf.paragraph(notes);
    }
    pdf.blank(2.0);
    pdf.note("No attendance, leave or advance deductions are tracked in this version.");
    pdf.signatures(&[(&staff.name, "Received by"), ("", "Authorised signatory")]);
    finish_in(pdf, "payslip", output_dir)
}

pub fn payroll_summary_report(db_path: &Path, month: &str) -> Result<PathBuf, AppError> {
    payroll_summary_report_in(db_path, month, None)
}

fn payroll_summary_report_in(
    db_path: &Path,
    month: &str,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let (start, end) = month_bounds(month)?;
    let connection = db::open(db_path)?;
    let payments = salary_payment_repo::by_month(&connection, month)?;
    let total = payments.iter().try_fold(0_i64, |sum, payment| {
        sum.checked_add(payment.amount_paise)
            .ok_or_else(|| AppError::InvariantViolated("payroll total overflow".into()))
    })?;

    let mut pdf = branded(
        db_path,
        "Bismi Complex - Payroll Summary",
        "Payroll summary",
    )?;
    pdf.key_value("Month", &month_label(month));
    pdf.key_value("Period", &format!("{start} to {end}"));
    pdf.key_value("Payments", &payments.len().to_string());
    pdf.section("Payments");
    pdf.table(
        &["Staff", "Paid on", "Method", "Amount"],
        &payments
            .iter()
            .map(|payment| {
                vec![
                    payment.staff_name.clone(),
                    payment.paid_on.clone(),
                    payment.payment_method.replace('_', " "),
                    format_pkr(payment.amount_paise),
                ]
            })
            .collect::<Vec<_>>(),
        &[4.0, 2.0, 2.0, 2.0],
    );
    pdf.money_total("Total paid", total);
    pdf.note("One salary payment per staff member per month.");
    pdf.signatures(&[("", "Prepared by"), ("", "Approved by")]);
    finish_in(pdf, "payroll_summary", output_dir)
}

fn report_rows(visits: &[crate::models::visit::Visit]) -> Vec<Vec<String>> {
    visits
        .iter()
        .map(|visit| {
            vec![
                visit.id.to_string(),
                visit.patient_name.clone(),
                visit.doctor_name.clone().unwrap_or_else(|| "—".into()),
                visit.status.clone(),
                format_pkr(visit.total_paise),
            ]
        })
        .collect()
}

fn expense_rows(expenses: &[crate::models::expense::Expense]) -> Vec<Vec<String>> {
    expenses
        .iter()
        .map(|expense| {
            vec![
                expense.spent_on.clone(),
                expense.category.clone(),
                expense.description.clone(),
                format_pkr(expense.amount_paise),
            ]
        })
        .collect()
}

fn receipts_table(pdf: &mut PdfReport, totals: &MethodTotals) {
    let mut rows: Vec<Vec<String>> = METHODS
        .iter()
        .map(|(method, label)| vec![(*label).to_owned(), format_pkr(totals.get(method))])
        .collect();
    rows.push(vec!["Total".into(), format_pkr(totals.total())]);
    pdf.table(&["Method", "Amount"], &rows, &[3.0, 2.0]);
}

fn doctor_table(rows: &[(String, i64, i64, i64)]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|(name, visits, revenue, cash)| {
            vec![
                name.clone(),
                visits.to_string(),
                format_pkr(*revenue),
                format_pkr(*cash),
            ]
        })
        .collect()
}

/// `2026-11` → `November 2026`; anything else unchanged.
fn month_label(month: &str) -> String {
    NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d")
        .map(|date| date.format("%B %Y").to_string())
        .unwrap_or_else(|_| month.to_owned())
}

fn parse_date(value: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("date must be YYYY-MM-DD".into()))
}

fn validate_range(range: DateRange) -> Result<(String, String), AppError> {
    let start = parse_date(&range.start_date)?;
    let end = parse_date(&range.end_date)?;
    if start > end {
        return Err(AppError::Validation(
            "start date must be on or before end date".into(),
        ));
    }
    Ok((
        start.format("%Y-%m-%d").to_string(),
        end.format("%Y-%m-%d").to_string(),
    ))
}

fn month_bounds(month: &str) -> Result<(String, String), AppError> {
    let parts: Vec<&str> = month.split('-').collect();
    let (year, month_number) = match parts.as_slice() {
        [year, month] => (year.parse::<i32>().ok(), month.parse::<u32>().ok()),
        _ => (None, None),
    };
    let (Some(year), Some(month_number)) = (year, month_number) else {
        return Err(AppError::Validation("month must be YYYY-MM".into()));
    };
    if !(1..=12).contains(&month_number) {
        return Err(AppError::Validation("month must be YYYY-MM".into()));
    }
    let start = NaiveDate::from_ymd_opt(year, month_number, 1)
        .ok_or_else(|| AppError::Validation("invalid month".into()))?;
    let (next_year, next_month) = if month_number == 12 {
        (year + 1, 1)
    } else {
        (year, month_number + 1)
    };
    let end = NaiveDate::from_ymd_opt(next_year, next_month, 1)
        .ok_or_else(|| AppError::Validation("invalid month".into()))?
        .pred_opt()
        .ok_or_else(|| AppError::Validation("invalid month".into()))?;
    Ok((
        start.format("%Y-%m-%d").to_string(),
        end.format("%Y-%m-%d").to_string(),
    ))
}

pub(crate) fn output_path(report_type: &str) -> Result<PathBuf, AppError> {
    let directory = db::database_path()?
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("reports");
    output_path_in(&directory, report_type)
}

fn output_path_in(directory: &Path, report_type: &str) -> Result<PathBuf, AppError> {
    std::fs::create_dir_all(directory)?;
    let stamp = Local::now().format("%Y%m%d_%H%M%S_%3f");
    Ok(directory.join(format!("{report_type}_{stamp}.pdf")))
}

pub(crate) fn finish_in(
    pdf: PdfReport,
    report_type: &str,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let path = match output_dir {
        Some(directory) => output_path_in(directory, report_type)?,
        None => output_path(report_type)?,
    };
    pdf.save(&path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::user::SessionUser;

    #[test]
    fn follow_up_line_only_when_set() {
        assert_eq!(follow_up_label(None), None);
        assert_eq!(follow_up_label(Some("  ")), None);
        assert_eq!(
            follow_up_label(Some("2025-11-28")).as_deref(),
            Some("28-Nov-2025")
        );
    }

    #[test]
    fn month_bounds_covers_full_month() {
        assert_eq!(
            month_bounds("2026-02").expect("bounds"),
            ("2026-02-01".to_string(), "2026-02-28".to_string())
        );
        assert_eq!(
            month_bounds("2024-02").expect("bounds"),
            ("2024-02-01".to_string(), "2024-02-29".to_string())
        );
        assert!(month_bounds("2026-13").is_err());
    }

    #[test]
    fn generates_all_eight_reports_from_seeded_data() {
        use std::time::{SystemTime, UNIX_EPOCH};

        use crate::models::doctor::CreateDoctor;
        use crate::models::expense::CreateExpense;
        use crate::models::patient::CreatePatient;
        use crate::models::salary_payment::CreateSalaryPayment;
        use crate::models::shift::{CloseShift, OpenShift};
        use crate::models::staff::CreateStaff;
        use crate::models::visit::{CreateVisit, CreateVisitCharge, SetVisitStatus};
        use crate::services::{
            doctor_service, expense_service, patient_service, salary_service, shift_service,
            staff_service, visit_service,
        };

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let base = std::env::temp_dir().join(format!("bismi-report-test-{nanos}"));
        let db_path = base.join("test.db");
        let output_dir = base.join("reports");
        std::fs::create_dir_all(&base).expect("temp directory");
        db::run_migrations(&db_path).expect("migrations");

        let shift = shift_service::open(
            &db_path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: Some("admin".into()),
                opening_cash_paise: 10_000,
            },
        )
        .expect("open shift");
        let doctor = doctor_service::create(
            &db_path,
            CreateDoctor {
                name: "Dr. Rao".into(),
                specialty: Some("General".into()),
                default_fee_paise: 30_000,
                specialty_detail: None,
            },
        )
        .expect("doctor");
        let patient = patient_service::create_or_find(
            &db_path,
            CreatePatient {
                name: "Test Patient".into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: None,
                gender: Some("male".into()),
                date_of_birth: None,
                age_years: Some(30),
                address: None,
                blood_group: None,
                allergies: None,
                chronic_conditions: None,
                notes: None,
            },
        )
        .expect("patient");
        let visit = visit_service::create(
            &db_path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: Some(doctor.id),
                notes: None,
            },
        )
        .expect("visit");

        // Reports use the shift's business date, not the creation timestamp.
        let day = shift.business_date.clone();
        let month = day[..7].to_string();
        // Seed an empty draft first; the Day Book report must refresh it later.
        daily_record_service::detail(&db_path, &day).expect("draft daily record");

        visit_service::add_charge(
            &db_path,
            CreateVisitCharge {
                visit_id: visit.id,
                category: "doctor_fee".into(),
                description: "Consultation".into(),
                amount_paise: 30_000,
                paid_method: Some("cash".into()),
                paid_reference: None,
            },
            "tester",
        )
        .expect("charge");
        visit_service::set_status(
            &db_path,
            visit.id,
            SetVisitStatus {
                status: "completed".into(),
            },
            Some("admin"),
        )
        .expect("complete visit");
        expense_service::create(
            &db_path,
            CreateExpense {
                shift_id: Some(shift.id),
                category: "supplies".into(),
                description: "Dressings".into(),
                amount_paise: 5_000,
                spent_on: "2026-11-26".into(),
                ..Default::default()
            },
            "accountant",
        )
        .expect("expense");
        let staff = staff_service::create(
            &db_path,
            CreateStaff {
                name: "Sana".into(),
                role: "receptionist".into(),
                phone: None,
                monthly_salary_paise: 30_000,
                joined_on: None,
                notes: None,
                assigned_ward_id: None,
            },
        )
        .expect("staff");
        salary_service::create(
            &db_path,
            CreateSalaryPayment {
                staff_id: staff.id,
                month: month.clone(),
                amount_paise: 30_000,
                paid_on: day.clone(),
                payment_method: "cash".into(),
                notes: None,
            },
            "accountant",
        )
        .expect("salary payment");
        shift_service::close(
            &db_path,
            CloseShift {
                shift_id: shift.id,
                actual_cash_paise: 35_000,
                notes: None,
                otp_code: None,
                qr_code: None,
            },
            &crate::models::user::SessionUser::test(crate::models::role::RoleProfile::Admin, None),
            crate::services::lan_guard::loopback(),
        )
        .expect("close shift");

        let range = DateRange {
            start_date: day.clone(),
            end_date: day.clone(),
        };
        let generated = vec![
            shift_report_in(&db_path, shift.id, Some(&output_dir)).expect("shift report"),
            daily_report_in(&db_path, &day, Some(&output_dir)).expect("daily report"),
            day_book_report_in(&db_path, &day, Some(&output_dir)).expect("day book report"),
            monthly_report_in(&db_path, &month, Some(&output_dir)).expect("monthly report"),
            payslip_report_in(
                &db_path,
                PayslipInput {
                    staff_id: staff.id,
                    month: month.clone(),
                },
                Some(&output_dir),
            )
            .expect("payslip"),
            payroll_summary_report_in(&db_path, &month, Some(&output_dir))
                .expect("payroll summary"),
            doctor_performance_report_in(&db_path, range.clone(), Some(&output_dir))
                .expect("doctor report"),
            expense_report_in(&db_path, range, Some(&output_dir)).expect("expense report"),
        ];
        assert_eq!(generated.len(), 8);
        let names = ["shift_closing_a4", "daily_report_a4", "day_book_a4", "monthly_report_a4",
            "payroll_slip_a4", "payroll_summary_a4", "doctor_performance_a4", "expense_report_a4"];
        for (path, name) in generated.into_iter().zip(names) {
            assert!(path.exists(), "missing {}", path.display());
            crate::reports::pdf::keep_sample(name, &std::fs::read(&path).expect("pdf"));
            assert!(
                std::fs::metadata(&path).expect("metadata").len() > 1000,
                "empty PDF {}",
                path.display()
            );
        }

        // The Day Book was generated from a draft seeded before these entries;
        // generating it must have refreshed the stored totals.
        let refreshed = daily_record_service::snapshot(&db_path, &day).expect("refreshed day");
        assert_eq!(refreshed.record.total_income_paise, 30_000);
        assert_eq!(refreshed.record.total_expense_paise, 5_000);
        assert_eq!(refreshed.record.total_payroll_paise, 30_000);
        assert_eq!(refreshed.record.closing_balance_paise, 5_000);
        std::fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn print_packet_requires_readiness_and_orders_sections() {
        use std::time::{SystemTime, UNIX_EPOCH};

        use crate::models::consultation::SaveConsultation;
        use crate::models::doctor::CreateDoctor;
        use crate::models::lab::{CreateLabOrder, CreateLabTest, RecordLabResult};
        use crate::models::patient::CreatePatient;
        use crate::models::prescription::{CreatePrescription, PrescriptionItemInput};
        use crate::models::shift::OpenShift;
        use crate::models::user::{Role, SessionUser};
        use crate::models::visit::{CreateVisit, SetVisitStatus};
        use crate::services::{
            consultation_service, doctor_service, lab_service, patient_service,
            prescription_service, shift_service, visit_service,
        };

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let base = std::env::temp_dir().join(format!("bismi-packet-test-{nanos}"));
        let db_path = base.join("test.db");
        let output_dir = base.join("packets");
        std::fs::create_dir_all(&base).expect("temp directory");
        db::run_migrations(&db_path).expect("migrations");

        let doctor = doctor_service::create(
            &db_path,
            CreateDoctor {
                name: "Dr. Rao".into(),
                specialty: None,
                default_fee_paise: 30_000,
                specialty_detail: None,
            },
        )
        .expect("doctor");
        let patient = patient_service::create_or_find(
            &db_path,
            CreatePatient {
                name: "Packet Patient".into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: None,
                gender: None,
                date_of_birth: None,
                age_years: None,
                address: None,
                blood_group: None,
                allergies: None,
                chronic_conditions: None,
                notes: None,
            },
        )
        .expect("patient");
        let shift = shift_service::open(
            &db_path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let visit = visit_service::create(
            &db_path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: Some(doctor.id),
                notes: None,
            },
        )
        .expect("visit");

        prescription_service::create(
            &db_path,
            CreatePrescription {
                visit_id: visit.id,
                doctor_id: Some(doctor.id),
                complaints: Some("Headache".into()),
                diagnosis: Some("Migraine".into()),
                advice: Some("Rest in a dark room, drink plenty of water, avoid screens and come back if the headache returns or vision changes".into()),
                follow_up_on: None,
                items: vec![PrescriptionItemInput {
                    medicine_name: "Amoxicillin clavulanate".into(),
                    dosage: Some("625mg tablet".into()),
                    frequency: Some("twice daily".into()),
                    duration_days: Some(3),
                    instructions: Some("Take after food with a full glass of water".into()),
                    drug_id: None,
                }],
            },
            &SessionUser::test(Role::Admin, None),
        )
        .expect("prescription");
        let test = lab_service::create_test(
            &db_path,
            CreateLabTest {
                name: "Hb".into(),
                category: None,
                sample_type: None,
                price_paise: 1_234_567,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("lab test");
        let order = lab_service::create_order(
            &db_path,
            CreateLabOrder {
                visit_id: visit.id,
                test_ids: vec![test.id],
                profile_ids: Vec::new(),
                notes: None,
            },
        )
        .expect("lab order");
        lab_service::record_result(
            &db_path,
            order.items[0].id,
            RecordLabResult {
                result_value: Some("13.2".into()),
                result_notes: None,
                manual_override: false,
                manual_reason: None,
            },
            &crate::models::user::SessionUser::test(crate::models::user::Role::Lab, None),
        )
        .expect("lab result");
        assert_lab_report(&db_path, order.id, visit.id, doctor.id);
        visit_service::set_status(
            &db_path,
            visit.id,
            SetVisitStatus {
                status: "completed".into(),
            },
            Some("reception"),
        )
        .expect("complete visit");

        assert_eq!(
            print_packet_in(&db_path, visit.id, Some(&output_dir))
                .err()
                .map(|error| error.code()),
            Some("PRINT_NOT_READY")
        );

        let doctor_actor =
            SessionUser::test_as(1, "doctor", "Dr. Rao", Role::Doctor, Some(doctor.id));
        consultation_service::save(
            &db_path,
            &doctor_actor,
            SaveConsultation {
                visit_id: visit.id,
                doctor_id: doctor.id,
                chief_complaints: Some("Headache".into()),
                examination_notes: None,
                diagnosis: Some("Migraine".into()),
                advice: None,
                follow_up_on: None,
                red_flags: None,
                complete: true,
                vitals_waiver_reason: None,
            },
        )
        .expect("consultation");

        let path = print_packet_in(&db_path, visit.id, Some(&output_dir)).expect("packet");
        assert!(path.exists(), "missing {}", path.display());
        let bytes = std::fs::read(&path).expect("pdf bytes");
        assert!(bytes.starts_with(b"%PDF"));
        let packet = build_print_packet(&db_path, visit.id).expect("packet text");
        let printed = packet.captured_text();
        for whole in [
            "Consultation print packet",
            "MEDICINE",
            "FREQUENCY",
            "Amoxicillin clavulanate",
            "625mg tablet",
            "twice daily",
            "TEST",
            "RESULT",
            "REFERENCE",
            "NOTES",
            "COMPLETED",
            "CATEGORY",
            "PAYMENT",
            "Rs. 12,345.67",
        ] {
            assert!(printed.iter().any(|text| text == whole), "{whole}: {printed:?}");
        }
        let sheet = build_prescription(&db_path, visit.id).expect("prescription");
        let keep = |name: &str, pdf: PdfReport| crate::reports::pdf::keep_sample(name, &pdf.into_bytes().expect("bytes"));
        keep("prescription_a4", build_prescription(&db_path, visit.id).expect("prescription"));
        keep("print_packet_a4", build_print_packet(&db_path, visit.id).expect("packet"));
        keep("invoice_a4", build_invoice(&db_path, visit.id, false).expect("invoice"));
        keep("invoice_a4_half", build_invoice(&db_path, visit.id, true).expect("invoice"));
        let receipt = crate::services::reports::pdf::invoice_receipt::bytes(&db_path, visit.id).expect("receipt");
        crate::reports::pdf::keep_sample("invoice_80mm", &receipt);
        let sheet = sheet.captured_text();
        for whole in ["Amoxicillin clavulanate", "625mg tablet", "twice daily"] {
            assert!(sheet.iter().any(|text| text == whole), "{whole}: {sheet:?}");
        }
        let invoice = || {
            let pdf = build_invoice(&db_path, visit.id, false).expect("invoice");
            pdf.captured_text().to_vec()
        };
        let pay = |amount_paise: i64| {
            let connection = db::open(&db_path).expect("open");
            let charge_id = connection
                .query_row("SELECT id FROM visit_charges", [], |row| row.get(0))
                .expect("charge");
            let input = crate::models::payment::RecordPayment {
                charge_id,
                amount_paise,
                method: "cash".into(),
                reference: None,
                notes: None,
            };
            crate::services::payment_service::record_payment(&db_path, input, "desk")
                .expect("payment");
        };
        for (paid, due) in [(0, "DUE Rs. 12,345.67"), (234_567, "DUE Rs. 10,000.00")] {
            if paid > 0 {
                pay(paid);
            }
            let text = invoice();
            assert!(text.contains(&due.to_owned()), "{text:?}");
            assert!(!text.contains(&"PAID".to_owned()), "{text:?}");
        }
        pay(1_000_000);
        let text = invoice();
        assert!(text.contains(&"PAID".to_owned()), "{text:?}");
        assert!(!text.iter().any(|line| line.starts_with("DUE")), "{text:?}");

        let cut: Vec<_> = printed.iter().filter(|text| text.contains('…')).collect();
        assert!(cut.is_empty(), "{cut:?}");
        assert!(printed.iter().any(|text| text.contains("changes")), "{printed:?}");
        std::fs::remove_dir_all(&base).ok();
    }

    /// Lab staff get the doctor, the token and, once it is done, the report.
    fn assert_lab_report(db_path: &Path, order_id: i64, visit_id: i64, doctor_id: i64) {
        use crate::models::lab::SetLabOrderStatus;
        use crate::models::user::Role;
        use crate::services::lab_service;

        let lab = SessionUser::test(Role::Lab, None);
        let read = || lab_service::get_order_for(db_path, order_id, &lab).expect("order");
        assert_eq!(read().token_label, None);
        db::open(db_path)
            .expect("open")
            .execute(
                "INSERT INTO visit_tokens (visit_id, doctor_id, token_number, business_date) \
                 VALUES (?1, ?2, 7, '2026-11-26')",
                [visit_id, doctor_id],
            )
            .expect("token");
        assert!(read().doctor_name.is_some());
        assert_eq!(read().token_label.as_deref(), Some("T-007"));
        let payload = serde_json::to_string(&read()).expect("json");
        assert!(!payload.to_lowercase().contains("paise"));
        let listed = lab_service::list_orders_for(db_path, &lab).expect("orders");
        assert_eq!(listed[0].token_label.as_deref(), Some("T-007"));

        lab_service::set_order_status(
            db_path,
            order_id,
            SetLabOrderStatus {
                status: "completed".into(),
            },
        )
        .expect("complete order");
        build_lab_report(db_path, visit_id, Some(order_id)).expect("report");
        db::open(db_path)
            .expect("open")
            .execute("UPDATE visit_tokens SET status = 'cancelled'", [])
            .expect("cancel");
        assert_eq!(read().token_label, None);
    }
}
