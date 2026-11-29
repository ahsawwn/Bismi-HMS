//! Premium 80mm receipts rendered as HTML/CSS for the browser print engine.
//! The browser handles typography, wrapping and spacing, so no hand-drawn
//! rules can cross text and long values are never clipped at an arbitrary
//! column boundary.

use std::fmt::Write;

const CSS: &str = include_str!("html_receipt.css");

#[derive(Debug)]
pub struct TokenReceipt {
    pub hospital: String,
    pub address: String,
    pub phone: String,
    pub token: String,
    pub date: String,
    pub time: String,
    pub patient: String,
    pub cnic: String,
    pub patient_phone: String,
    pub doctor: String,
    pub specialty: Option<String>,
    pub shift: Option<String>,
    pub fee: String,
    pub footer: String,
}

#[derive(Debug)]
pub struct InvoiceItem {
    pub name: String,
    pub qty: String,
    pub amount: String,
    pub tests: Vec<String>,
}

#[derive(Debug)]
pub struct InvoiceReceipt {
    pub hospital: String,
    pub address: String,
    pub phone: String,
    pub registration: String,
    pub invoice_number: String,
    pub date: String,
    pub patient: String,
    pub cnic: String,
    pub patient_phone: String,
    pub doctor: Option<String>,
    pub shift: Option<String>,
    pub items: Vec<InvoiceItem>,
    pub payments: Vec<(String, String)>,
    pub subtotal: String,
    pub amount_due: Option<String>,
    pub cashier: Option<String>,
    pub footer: String,
}

pub fn token_html(r: &TokenReceipt) -> String {
    let mut body = header(&r.hospital, &r.address, &r.phone, "");
    let _ = write!(
        body,
        "<div class=\"hero\"><div class=\"eyebrow\">Your token</div>\
         <div class=\"headline\">{}</div>",
        esc(&r.token)
    );
    let _ = write!(body, "{}", row("Date", &r.date));
    let _ = write!(body, "{}", row("Time", &r.time));
    body.push_str("</div>");

    let mut patient = vec![
        row("Name", &r.patient),
        row("CNIC", &r.cnic),
        row("Phone", &r.patient_phone),
    ];
    body.push_str(&section("Patient", &patient));
    patient.clear();

    let mut consultant = vec![row("Doctor", &r.doctor)];
    if let Some(specialty) = r.specialty.as_deref().filter(|value| !value.is_empty()) {
        consultant.push(row("Specialty", specialty));
    }
    if let Some(shift) = r.shift.as_deref() {
        consultant.push(row("Shift", shift));
    }
    body.push_str(&section("Consultant", &consultant));
    let _ = write!(
        body,
        "<div class=\"emphasis\"><span>Consultation fee</span><span class=\"amount\">{}</span></div>",
        esc(&r.fee)
    );
    let _ = write!(body, "{}", footer("Please wait until called.", &r.footer));
    document("Token slip", body)
}

pub fn invoice_html(r: &InvoiceReceipt) -> String {
    let mut body = header(&r.hospital, &r.address, &r.phone, &r.registration);
    let _ = write!(
        body,
        "<div class=\"hero\"><div class=\"eyebrow\">Invoice</div>\
         <div class=\"headline small\">{}</div>",
        esc(&r.invoice_number)
    );
    let _ = write!(body, "{}", row("Date", &r.date));
    body.push_str("</div>");

    let mut bill_to = vec![
        row("Patient", &r.patient),
        row("CNIC", &r.cnic),
        row("Phone", &r.patient_phone),
    ];
    if let Some(doctor) = r.doctor.as_deref() {
        bill_to.push(row("Doctor", doctor));
    }
    if let Some(shift) = r.shift.as_deref() {
        bill_to.push(row("Shift", shift));
    }
    body.push_str(&section("Bill to", &bill_to));

    body.push_str("<section><div class=\"section-title\">Charges</div>");
    for item in &r.items {
        body.push_str(&item_html(item));
    }
    body.push_str(
        "</section><section class=\"summary\"><div class=\"section-title\">Summary</div>",
    );
    let _ = write!(body, "{}", row("Subtotal", &r.subtotal));
    for (label, amount) in &r.payments {
        let _ = write!(body, "{}", row(label, amount));
    }
    let (label, value) = match &r.amount_due {
        Some(due) => ("AMOUNT DUE", due.as_str()),
        None => ("PAID IN FULL", ""),
    };
    let _ = write!(
        body,
        "<div class=\"total\"><span>{}</span><span>{}</span></div></section>",
        label,
        esc(value)
    );
    if let Some(cashier) = r.cashier.as_deref() {
        let _ = write!(body, "{}", row("Cashier", cashier));
    }
    let _ = write!(body, "{}", footer("Thank you for visiting!", &r.footer));
    document("Invoice receipt", body)
}

fn header(hospital: &str, address: &str, phone: &str, registration: &str) -> String {
    let mut out = format!("<header><div class=\"brand\">{}</div>", esc(hospital));
    for value in [address, phone, registration]
        .iter()
        .filter(|value| !value.trim().is_empty())
    {
        let _ = write!(out, "<div class=\"sub\">{}</div>", esc(value));
    }
    out.push_str("</header>");
    out
}

fn section(title: &str, rows: &[String]) -> String {
    let mut out = format!("<section><div class=\"section-title\">{}</div>", esc(title));
    for row in rows {
        out.push_str(row);
    }
    out.push_str("</section>");
    out
}

fn row(label: &str, value: &str) -> String {
    format!(
        "<div class=\"row\"><span class=\"k\">{}</span><span class=\"v\">{}</span></div>",
        esc(label),
        esc(value)
    )
}

fn item_html(item: &InvoiceItem) -> String {
    let tests = if item.tests.is_empty() {
        String::new()
    } else {
        let names = item
            .tests
            .iter()
            .map(|test| esc(test))
            .collect::<Vec<_>>()
            .join(" · ");
        format!("<div class=\"tests\">{names}</div>")
    };
    format!(
        "<div class=\"item\"><div class=\"item-main\"><span class=\"name\">{}</span>\
         <span class=\"meta\">Qty {}</span><span class=\"amount\">{}</span></div>{}</div>",
        esc(&item.name),
        esc(&item.qty),
        esc(&item.amount),
        tests
    )
}

fn footer(message: &str, note: &str) -> String {
    format!(
        "<footer><div>{}</div><div class=\"footnote\">{}</div></footer>",
        esc(message),
        esc(note)
    )
}

fn document(title: &str, body: String) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <title>{}</title><style>{CSS}</style></head><body><div class=\"sheet\">{body}</div></body></html>",
        esc(title)
    )
}

fn esc(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_html_keeps_date_and_fee_and_escapes_values() {
        let html = token_html(&TokenReceipt {
            hospital: "Bismi <Hospital>".into(),
            address: "Main Road".into(),
            phone: "0300-1234567".into(),
            token: "T-001".into(),
            date: "28 Nov 2026".into(),
            time: "09:54 AM".into(),
            patient: "John & Mary".into(),
            cnic: "35201-1234567-1".into(),
            patient_phone: "0300-999".into(),
            doctor: "Dr Ahmed".into(),
            specialty: None,
            shift: Some("morning".into()),
            fee: "Rs 500.00".into(),
            footer: "Keep this slip".into(),
        });
        assert!(html.contains("28 Nov 2026"));
        assert!(html.contains("Rs 500.00"));
        assert!(html.contains("Bismi &lt;Hospital&gt;"));
        assert!(html.contains("John &amp; Mary"));
    }

    #[test]
    fn invoice_html_prints_dates_amounts_and_tests() {
        let html = invoice_html(&InvoiceReceipt {
            hospital: "Bismi Complex Hospital".into(),
            address: String::new(),
            phone: String::new(),
            registration: String::new(),
            invoice_number: "INV-20261128-1".into(),
            date: "28 Nov 2026".into(),
            patient: "John Doe".into(),
            cnic: "-".into(),
            patient_phone: "-".into(),
            doctor: None,
            shift: None,
            items: vec![InvoiceItem {
                name: "Full blood count".into(),
                qty: "1".into(),
                amount: "Rs 300.00".into(),
                tests: vec!["Hb".into(), "TLC".into()],
            }],
            payments: vec![("Paid (cash)".into(), "Rs 200.00".into())],
            subtotal: "Rs 300.00".into(),
            amount_due: Some("Rs 100.00".into()),
            cashier: Some("Fatima".into()),
            footer: "Thank you".into(),
        });
        assert!(html.contains("28 Nov 2026"));
        assert!(html.contains("Rs 100.00"));
        assert!(html.contains("Hb · TLC"));
        assert!(html.contains("AMOUNT DUE"));
    }
}
