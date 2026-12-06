//! Patient statement (A4) on the Rust builder: charges grouped by visit, the
//! payments on them and the net balance for a date range. Letterhead paper is
//! the default, so the hospital header prints only with
//! `statement.show_hospital_header = true`. The pdfme `patient_statement_a4`
//! template draws the same `StatementData` in the browser.

use std::path::{Path, PathBuf};

use chrono::Local;

use crate::db::{self, repositories::settings_repo};
use crate::errors::AppError;
use crate::models::patient_billing::StatementRange;
use crate::reports::pdf::{format_pkr, PdfReport};
use crate::services::report_service;

use super::statement_data::statement_data;

pub fn statement_pdf(db_path: &Path, range: StatementRange) -> Result<PathBuf, AppError> {
    let path = report_service::output_path("patient_statement")?;
    build(db_path, &range)?.save(&path)?;
    Ok(path)
}

/// Web front door: the same statement without a server-side file.
pub fn statement_bytes(db_path: &Path, range: StatementRange) -> Result<Vec<u8>, AppError> {
    build(db_path, &range)?.into_bytes()
}

pub(super) fn build(db_path: &Path, range: &StatementRange) -> Result<PdfReport, AppError> {
    let data = statement_data(db_path, range)?;
    let title = format!("Statement - {}", data.patient_name);
    let header = settings_repo::get(&db::open(db_path)?, "statement.show_hospital_header")?
        .is_some_and(|value| value.eq_ignore_ascii_case("true"));
    let mut pdf = if header {
        report_service::branded(db_path, &title, "Patient statement")?
    } else {
        let mut pdf = PdfReport::new(&title)?;
        pdf.title("Patient statement");
        pdf
    };
    let text = |value: &Option<String>| value.clone().unwrap_or_else(|| "—".into());
    pdf.key_value_wrapped("Patient", &format!("{} (#{})", data.patient_name, data.patient_id));
    pdf.key_value("CNIC", &format!("{}   Phone: {}", text(&data.cnic), text(&data.phone)));
    pdf.key_value("Period", &format!("{} to {}", data.from_date, data.to_date));
    pdf.summary_card(&[
        ("Total billed", format_pkr(data.total_billed_paise)),
        ("Total paid", format_pkr(data.total_paid_paise)),
        ("Outstanding", format_pkr(data.outstanding_paise)),
    ]);

    pdf.section("Charges");
    if data.visits.is_empty() {
        pdf.paragraph("No charges in this period.");
    } else {
        // The visit is named on its first charge only, so the groups read apart.
        let rows: Vec<Vec<String>> = data
            .visits
            .iter()
            .flat_map(|visit| {
                visit.charges.iter().enumerate().map(move |(index, charge)| {
                    let (date, label) = if index == 0 {
                        (visit.business_date.clone(), visit.label.clone())
                    } else {
                        (String::new(), String::new())
                    };
                    vec![
                        date,
                        label,
                        charge.description.clone(),
                        format_pkr(charge.amount_paise),
                        format_pkr(charge.paid_paise),
                        format_pkr(charge.balance_paise),
                    ]
                })
            })
            .collect();
        let headers = ["Date", "Visit / invoice", "Description", "Amount", "Paid", "Balance"];
        pdf.table(&headers, &rows, &[20.0, 30.0, 46.0, 22.0, 22.0, 22.0]);
    }

    pdf.section("Payments");
    if data.payments.is_empty() {
        pdf.paragraph("No payments on these charges.");
    } else {
        let rows: Vec<Vec<String>> = data
            .payments
            .iter()
            .map(|p| {
                let kind = if p.reversal { " (reversal)" } else { "" };
                vec![
                    p.business_date.clone(),
                    format!("{}{kind}", p.method),
                    p.charge_description.clone(),
                    p.reference.clone().unwrap_or_default(),
                    format_pkr(p.amount_paise),
                ]
            })
            .collect();
        let headers = ["Date", "Method", "Charge", "Reference", "Amount"];
        pdf.table(&headers, &rows, &[20.0, 28.0, 50.0, 40.0, 24.0]);
    }
    pdf.rule();
    pdf.money_row("Net balance due", data.outstanding_paise);
    let generated = Local::now().format("%Y-%m-%d %H:%M");
    pdf.page_footers(&format!("Statement generated {generated}"));
    Ok(pdf)
}
