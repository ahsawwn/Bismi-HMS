//! Raw ESC/POS receipts for the POS-80: dithered logo plus crisp text.

use crate::services::reports::escpos_writer::EscPos;
use crate::services::reports::html_receipt::{InvoiceReceipt, TokenReceipt};

pub fn token_bytes(r: &TokenReceipt) -> Vec<u8> {
    let mut out = EscPos::new();
    header(&mut out, &r.hospital, &r.address, &r.phone, "");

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

pub fn invoice_bytes(r: &InvoiceReceipt) -> Vec<u8> {
    let mut out = EscPos::new();
    header(&mut out, &r.hospital, &r.address, &r.phone, &r.registration);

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

fn header(out: &mut EscPos, hospital: &str, address: &str, phone: &str, registration: &str) {
    out.logo();
    out.line("");
    // Bold Font A is the clearest option on POS-80; double-height glyphs look
    // stretched and lose stroke weight on this driver.
    out.bold(true);
    out.fitted_line(if hospital.trim().is_empty() {
        "BISMI COMPLEX HOSPITAL"
    } else {
        hospital
    });
    out.bold(false);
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
mod tests {
    use super::*;
    use crate::services::reports::html_receipt::InvoiceItem;

    fn token() -> TokenReceipt {
        TokenReceipt {
            hospital: "Bismi Complex Hospital".into(),
            address: "Rawalpindi".into(),
            phone: "051-0000000".into(),
            token: "T-001".into(),
            date: "28 Nov 2026".into(),
            time: "10:06 AM".into(),
            patient: "John Doe".into(),
            cnic: "no CNIC".into(),
            patient_phone: "-".into(),
            doctor: "Dr Ahmed Khan".into(),
            specialty: Some("General Medicine".into()),
            shift: Some("morning".into()),
            fee: "Rs 500.00".into(),
            footer: "Kindly keep this slip safe.".into(),
        }
    }

    #[test]
    fn token_mixes_raster_logo_with_right_aligned_date_and_fee() {
        let bytes = token_bytes(&token());
        assert!(bytes
            .windows(8)
            .any(|w| w == [0x1d, b'v', b'0', 0, 8, 0, 64, 0]));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("Date"));
        assert!(text.contains("28 Nov 2026"));
        assert!(text.contains("Rs 500.00"));
    }

    #[test]
    fn invoice_keeps_amounts_on_the_right() {
        let receipt = InvoiceReceipt {
            hospital: "Bismi Complex Hospital".into(),
            address: String::new(),
            phone: String::new(),
            registration: String::new(),
            invoice_number: "BCH-20261129-001".into(),
            date: "28 Nov 2026".into(),
            patient: "John Doe".into(),
            cnic: "no CNIC".into(),
            patient_phone: "-".into(),
            doctor: None,
            shift: None,
            items: vec![InvoiceItem {
                name: "Consultation".into(),
                qty: "1".into(),
                amount: "Rs 500.00".into(),
                tests: Vec::new(),
            }],
            payments: vec![("Paid (cash)".into(), "Rs 500.00".into())],
            subtotal: "Rs 500.00".into(),
            amount_due: None,
            cashier: None,
            footer: "Thank you for visiting!".into(),
        };
        let bytes = invoice_bytes(&receipt);
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.lines().any(|line| line.ends_with("Rs 500.00")));
        assert!(text.contains("PAID IN FULL"));
    }
}
