//! Raw ESC/POS receipts for the POS-80: dithered logo plus crisp text.

use super::escpos_writer::EscPos;
use super::html_receipt::{InvoiceReceipt, TokenReceipt};
use super::thermal_style::{HospitalFont, ThermalStyle};

pub fn token_bytes_with_style(r: &TokenReceipt, style: ThermalStyle) -> Vec<u8> {
    let mut out = EscPos::styled(style);
    header(&mut out, &r.hospital, &r.address, &r.phone, "", style);

    out.section("YOUR TOKEN");
    out.align(1);
    out.bold(true);
    out.size(2, 2);
    out.line(&r.token);
    out.size(1, 1);
    out.bold(false);
    out.align(0);
    out.row("Date", &r.date);
    out.row("Time", &r.time);
    out.rule('-');

    out.section("PATIENT");
    out.row("Name", &r.patient);
    out.row("CNIC", &r.cnic);
    out.row("Phone", &r.patient_phone);
    out.section("CONSULTANT");
    out.row("Doctor", &r.doctor);
    if let Some(specialty) = r.specialty.as_deref() {
        out.paragraph(specialty);
    }
    if let Some(shift) = r.shift.as_deref() {
        out.row("Shift", shift);
    }
    out.bold(true);
    out.row("Consultation fee", &r.fee);
    out.rule('=');
    out.bold(false);

    out.align(1);
    out.line("Please wait until called.");
    footer(&mut out, &r.footer);
    out.finish()
}

pub fn invoice_bytes_with_style(r: &InvoiceReceipt, style: ThermalStyle) -> Vec<u8> {
    let mut out = EscPos::styled(style);
    header(
        &mut out,
        &r.hospital,
        &r.address,
        &r.phone,
        &r.registration,
        style,
    );

    out.section("INVOICE");
    out.align(1);
    out.bold(true);
    out.size(1, 2);
    out.line(&r.invoice_number);
    out.size(1, 1);
    out.bold(false);
    out.align(0);
    out.row("Date", &r.date);
    out.rule('-');

    out.section("BILL TO");
    out.row("Patient", &r.patient);
    out.row("CNIC", &r.cnic);
    out.row("Phone", &r.patient_phone);
    if let Some(doctor) = r.doctor.as_deref() {
        out.row("Doctor", doctor);
    }
    if let Some(shift) = r.shift.as_deref() {
        out.row("Shift", shift);
    }
    out.rule('-');

    out.section("CHARGES");
    for item in &r.items {
        out.row(&format!("{} x{}", item.name, item.qty), &item.amount);
        for test in &item.tests {
            out.line(&format!("  - {test}"));
        }
    }
    out.rule('-');

    out.section("SUMMARY");
    out.row("Subtotal", &r.subtotal);
    for (label, amount) in &r.payments {
        out.row(label, amount);
    }
    out.bold(true);
    out.rule('=');
    match &r.amount_due {
        Some(due) => out.row("AMOUNT DUE", due),
        None => out.line("PAID IN FULL"),
    }
    out.rule('=');
    out.bold(false);

    if let Some(cashier) = r.cashier.as_deref() {
        out.row("Cashier", cashier);
    }
    out.align(1);
    footer(&mut out, &r.footer);
    out.finish()
}

fn header(
    out: &mut EscPos,
    hospital: &str,
    address: &str,
    phone: &str,
    registration: &str,
    style: ThermalStyle,
) {
    out.logo();
    if style.logo_enabled {
        out.line("");
    }
    let name = if hospital.trim().is_empty() {
        "BISMI COMPLEX HOSPITAL"
    } else {
        hospital
    };
    match style.hospital_font {
        HospitalFont::Regular => out.fitted_line(name),
        HospitalFont::Bold => {
            out.bold(true);
            out.fitted_line(name);
            out.bold(false);
        }
        HospitalFont::DoubleHeight => {
            out.size(1, 2);
            out.fitted_line(name);
            out.size(1, 1);
        }
    }
    for value in [address, phone, registration]
        .iter()
        .filter(|value| !value.trim().is_empty())
    {
        out.fitted_line(value);
    }
    out.rule('=');
    out.align(0);
}

fn footer(out: &mut EscPos, note: &str) {
    out.align(1);
    for line in note.lines().filter(|line| !line.trim().is_empty()) {
        out.fitted_line(line);
    }
}

#[cfg(test)]
#[path = "escpos_receipt_tests.rs"]
mod tests;
