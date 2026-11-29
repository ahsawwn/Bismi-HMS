use super::{invoice_bytes_with_style, token_bytes_with_style, InvoiceReceipt, TokenReceipt};
use crate::services::reports::html_receipt::InvoiceItem;
use crate::services::reports::thermal_style::{HospitalFont, ThermalStyle};

/// Drop ESC/POS control bytes and bitmap data so text assertions see only glyphs.
fn printable(bytes: &[u8]) -> String {
    bytes
        .iter()
        .filter(|&&byte| byte == b'\n' || (0x20..=0x7e).contains(&byte))
        .map(|&byte| byte as char)
        .collect()
}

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
    let bytes = token_bytes_with_style(&token(), ThermalStyle::default());
    assert!(bytes
        .windows(8)
        .any(|w| w == [0x1d, b'v', b'0', 0, 8, 0, 64, 0]));
    let text = printable(&bytes);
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
    let bytes = invoice_bytes_with_style(&receipt, ThermalStyle::default());
    let text = printable(&bytes);
    assert!(text.lines().any(|line| line.ends_with("Rs 500.00")));
    assert!(text.contains("PAID IN FULL"));
}

#[test]
fn hidden_logo_and_double_height_name_follow_saved_style() {
    let bytes = token_bytes_with_style(
        &token(),
        ThermalStyle {
            logo_enabled: false,
            hospital_font: HospitalFont::DoubleHeight,
            ..ThermalStyle::default()
        },
    );
    assert!(!bytes
        .windows(8)
        .any(|w| w == [0x1d, b'v', b'0', 0, 8, 0, 64, 0]));
    assert!(bytes.windows(3).any(|w| w == [0x1d, b'!', 0x01]));
}

#[test]
fn regular_font_does_not_enlarge_the_hospital_name() {
    let bytes = token_bytes_with_style(
        &token(),
        ThermalStyle {
            hospital_font: HospitalFont::Regular,
            ..ThermalStyle::default()
        },
    );
    assert!(!bytes.windows(3).any(|w| w == [0x1d, b'!', 0x01]));
}

#[test]
fn saved_paper_width_changes_row_padding() {
    let bytes = token_bytes_with_style(
        &token(),
        ThermalStyle {
            columns: 32,
            ..ThermalStyle::default()
        },
    );
    let expected = format!("Date{}{}", " ".repeat(17), "28 Nov 2026");
    assert_eq!(expected.chars().count(), 32);
    assert!(bytes
        .windows(expected.len())
        .any(|window| window == expected.as_bytes()));
}
