//! Patient statement (A4): charges grouped by visit, the payments on them and
//! the net balance for a date range. Letterhead paper is the default, so the
//! hospital header prints only with `statement.show_hospital_header = true`.

use std::path::{Path, PathBuf};

use chrono::Local;

use crate::db::{
    self,
    repositories::{patient_billing_repo, patient_repo, settings_repo},
};
use crate::errors::AppError;
use crate::models::patient_billing::{BillingCharge, StatementRange};
use crate::models::payment::method_label;
use crate::reports::pdf::{format_pkr, PdfReport};
use crate::services::report_service;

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
    super::require_date(&range.from_date)?;
    super::require_date(&range.to_date)?;
    if range.from_date > range.to_date {
        return Err(AppError::Validation("from must not be later than to".into()));
    }
    let connection = db::open(db_path)?;
    let patient = patient_repo::find_by_id(&connection, range.patient_id)?
        .ok_or_else(|| AppError::NotFound(format!("patient {}", range.patient_id)))?;
    let charges: Vec<BillingCharge> = patient_billing_repo::charges(&connection, patient.id)?
        .into_iter()
        .filter(|c| c.charge.status != "voided")
        .filter(|c| c.business_date >= range.from_date && c.business_date <= range.to_date)
        .collect();
    let ids: Vec<i64> = charges.iter().map(|c| c.charge.id).collect();
    let payments: Vec<_> = patient_billing_repo::payments(&connection, patient.id)?
        .into_iter()
        .filter(|p| ids.contains(&p.payment.charge_id))
        .collect();
    let summary = super::summarize(patient.id, &charges);

    let title = format!("Statement - {}", patient.name);
    let header = settings_repo::get(&connection, "statement.show_hospital_header")?
        .is_some_and(|value| value.eq_ignore_ascii_case("true"));
    let mut pdf = if header {
        report_service::branded(db_path, &title, "Patient statement")?
    } else {
        let mut pdf = PdfReport::new(&title)?;
        pdf.title("Patient statement");
        pdf
    };
    let text = |value: &Option<String>| value.clone().unwrap_or_else(|| "—".into());
    pdf.key_value_wrapped("Patient", &format!("{} (#{})", patient.name, patient.id));
    pdf.key_value("CNIC", &format!("{}   Phone: {}", text(&patient.cnic), text(&patient.phone)));
    pdf.key_value("Period", &format!("{} to {}", range.from_date, range.to_date));
    pdf.summary_card(&[
        ("Total billed", format_pkr(summary.total_billed_paise)),
        ("Total paid", format_pkr(summary.total_paid_paise)),
        ("Outstanding", format_pkr(summary.outstanding_paise)),
    ]);

    pdf.section("Charges");
    if charges.is_empty() {
        pdf.paragraph("No charges in this period.");
    } else {
        let rows: Vec<Vec<String>> = charges
            .iter()
            .map(|c| {
                let visit = c.invoice_number.clone().unwrap_or_else(|| format!("Visit #{}", c.charge.visit_id));
                vec![
                    c.business_date.clone(),
                    visit,
                    c.charge.description.clone(),
                    format_pkr(c.charge.amount_paise),
                    format_pkr(c.charge.paid_paise),
                    format_pkr(c.charge.balance_paise),
                ]
            })
            .collect();
        let headers = ["Date", "Visit / invoice", "Description", "Amount", "Paid", "Balance"];
        pdf.table(&headers, &rows, &[20.0, 30.0, 46.0, 22.0, 22.0, 22.0]);
    }

    pdf.section("Payments");
    if payments.is_empty() {
        pdf.paragraph("No payments on these charges.");
    } else {
        let rows: Vec<Vec<String>> = payments
            .iter()
            .map(|row| {
                let p = &row.payment;
                let kind = if p.reversal_of_payment_id.is_some() { " (reversal)" } else { "" };
                vec![
                    p.business_date.clone(),
                    format!("{}{kind}", method_label(&p.method)),
                    row.charge_description.clone(),
                    p.reference.clone().unwrap_or_default(),
                    format_pkr(p.amount_paise),
                ]
            })
            .collect();
        let headers = ["Date", "Method", "Charge", "Reference", "Amount"];
        pdf.table(&headers, &rows, &[20.0, 28.0, 50.0, 40.0, 24.0]);
    }
    pdf.rule();
    pdf.money_row("Net balance due", summary.outstanding_paise);
    let generated = Local::now().format("%Y-%m-%d %H:%M");
    pdf.page_footers(&format!("Statement generated {generated}"));
    Ok(pdf)
}
