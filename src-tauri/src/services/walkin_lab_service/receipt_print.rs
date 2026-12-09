//! Walk-in lab receipt drawn for the 80mm PDF and as raw ESC/POS. Wording is
//! shared by both; the pdfme template (`scripts/walkin-lab-receipt-builtin.mjs`,
//! filled by `walkinReceiptInput.ts`) uses the same lines — change all together.

use crate::models::walkin_lab::WalkinLabReceipt;
use crate::reports::pdf::format_pkr;
use crate::services::reports::escpos_writer::EscPos;
use crate::services::reports::pdf::pdf_thermal::{ThermalDoc, FONT_BODY, FONT_SMALL, THERMAL_WIDTH_MM};
use crate::services::reports::thermal_style::ThermalStyle;

pub const TITLE: &str = "LAB WALK-IN RECEIPT";
pub const READY: &str = "*** RESULTS READY ***";
pub const FOOTER: [&str; 2] = ["Sample collected at Lab Counter", "Keep this receipt to collect results"];
/// Longest test name kept on the price line before it gets a line of its own.
const INLINE_NAME_CHARS: usize = 22;

pub fn meta_line(receipt: &WalkinLabReceipt) -> String {
    format!("Date: {}    Time: {}", receipt.date, receipt.time)
}

/// ("PAID (Cash)", amount) — "PAID" alone when nothing was taken.
pub fn paid_label(receipt: &WalkinLabReceipt) -> String {
    match receipt.payment_method.as_deref() {
        Some(method) => format!("PAID ({method})"),
        None => "PAID".into(),
    }
}

pub fn balance_note(receipt: &WalkinLabReceipt) -> Option<&'static str> {
    (receipt.balance_paise > 0).then_some("Balance must be paid before collecting results")
}

fn patient_rows(receipt: &WalkinLabReceipt) -> Vec<(&'static str, String)> {
    let mut rows = vec![("Patient:", receipt.patient_name.clone())];
    if let Some(cnic) = receipt.cnic.as_deref() {
        rows.push(("CNIC:", cnic.to_owned()));
    }
    if let Some(phone) = receipt.phone.as_deref() {
        rows.push(("Phone:", phone.to_owned()));
    }
    rows
}

pub fn build(receipt: &WalkinLabReceipt) -> ThermalDoc {
    let mut doc = ThermalDoc::new(THERMAL_WIDTH_MM);
    doc.draw_hospital_name(&receipt.hospital_name);
    if let Some(phone) = receipt.hospital_phone.as_deref() {
        doc.draw_centered(phone, FONT_SMALL, false);
    }
    doc.draw_double_divider();
    doc.draw_centered(TITLE, 10.0, true);
    doc.draw_centered(&meta_line(receipt), FONT_BODY, false);
    doc.draw_dashed_divider();
    for (label, value) in patient_rows(receipt) {
        doc.draw_paragraph(&format!("{label} {value}"), FONT_BODY);
    }
    doc.draw_dashed_divider();
    doc.draw_section("TESTS ORDERED");
    for item in &receipt.items {
        let amount = format_pkr(item.amount_paise);
        if item.description.chars().count() > INLINE_NAME_CHARS {
            doc.draw_paragraph(&item.description, FONT_BODY);
            doc.draw_row("", &amount, FONT_BODY, false);
        } else {
            doc.draw_row(&item.description, &amount, FONT_BODY, false);
        }
    }
    doc.draw_dashed_divider();
    doc.draw_row("TOTAL", &format_pkr(receipt.total_paise), 9.0, true);
    doc.draw_row(&paid_label(receipt), &format_pkr(receipt.paid_paise), FONT_BODY, false);
    if receipt.balance_paise > 0 {
        doc.draw_row("BALANCE", &format_pkr(receipt.balance_paise), 9.0, true);
        if let Some(note) = balance_note(receipt) {
            doc.draw_centered(note, FONT_SMALL, true);
        }
    }
    doc.draw_dashed_divider();
    doc.draw_centered(READY, 9.0, true);
    doc.draw_centered(&receipt.reporting_time, 11.0, true);
    doc.draw_dashed_divider();
    for line in FOOTER {
        doc.draw_centered(line, FONT_SMALL, false);
    }
    doc.draw_dashed_divider();
    doc
}

pub fn escpos(receipt: &WalkinLabReceipt, style: ThermalStyle, credit: Option<&str>) -> Vec<u8> {
    let mut out = EscPos::styled(style);
    out.align(1);
    out.fitted_line(&receipt.hospital_name);
    if let Some(phone) = receipt.hospital_phone.as_deref() {
        out.line(phone);
    }
    out.rule('=');
    out.bold(true);
    out.line(TITLE);
    out.bold(false);
    out.line(&meta_line(receipt));
    out.align(0);
    out.rule('-');
    for (label, value) in patient_rows(receipt) {
        out.paragraph(&format!("{label} {value}"));
    }
    out.rule('-');
    out.section("TESTS ORDERED");
    for item in &receipt.items {
        out.row(&format!("  {}", item.description), &format_pkr(item.amount_paise));
    }
    out.rule('-');
    out.bold(true);
    out.row("TOTAL", &format_pkr(receipt.total_paise));
    out.bold(false);
    out.row(&paid_label(receipt), &format_pkr(receipt.paid_paise));
    if receipt.balance_paise > 0 {
        out.bold(true);
        out.row("BALANCE", &format_pkr(receipt.balance_paise));
        out.bold(false);
        if let Some(note) = balance_note(receipt) {
            out.paragraph(note);
        }
    }
    out.rule('-');
    out.align(1);
    out.bold(true);
    out.line(READY);
    out.size(1, 2);
    out.line(&receipt.reporting_time);
    out.size(1, 1);
    out.bold(false);
    out.rule('-');
    for line in FOOTER {
        out.line(line);
    }
    out.rule('-');
    if let Some(credit) = credit {
        // Thermal code pages have no middle dot.
        out.line(&credit.replace('·', "-"));
    }
    out.align(0);
    out.finish()
}
