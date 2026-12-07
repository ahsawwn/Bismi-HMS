use super::typography::display;
use super::*;

#[test]
fn builds_pdf_with_bundled_font() {
    let mut pdf = PdfReport::new("Bismi test").expect("document");
    pdf.title("Test report");
    pdf.key_value("Amount", &format_pkr(123_456));
    pdf.table(&["Item", "Amount"], &[vec!["Consultation".to_string(), format_pkr(30_000)]], &[3.0, 2.0]);
    let path = std::env::temp_dir().join(format!("bismi-pdf-test-{}.pdf", std::process::id()));
    pdf.save(&path).expect("save");
    let bytes = std::fs::read(&path).expect("read");
    assert!(bytes.starts_with(b"%PDF"));
    assert!(bytes.len() > 1000);
    std::fs::remove_file(path).ok();
}

#[test]
fn page_one_keeps_the_letterhead_reserve() {
    let pdf = PdfReport::new("Reserve").expect("document");
    assert!((pdf.y.0 - (297.0 - 55.0)).abs() < 0.01);
    let half = PdfReport::new_half_a4("Half").expect("document");
    assert!((half.y.0 - (210.0 - 12.0)).abs() < 0.01);
}

#[test]
fn later_pages_continue_and_every_page_is_numbered() {
    let mut pdf = PdfReport::new("Long").expect("document");
    let rows: Vec<Vec<String>> = (0..80).map(|i| vec![format!("Row {i}"), format_pkr(i * 100)]).collect();
    pdf.table(&["Item", "Amount"], &rows, &[3.0, 1.0]);
    assert!(pdf.page_count() >= 2);
    pdf.finish_for_test();
    let text = pdf.captured_text();
    assert!(text.iter().any(|t| t == "Continued from page 1"));
    let total = pdf.page_count();
    for page in 1..=total {
        assert!(text.iter().any(|t| *t == format!("Page {page} of {total}")), "{page}");
    }
    // The header is repeated on the next page.
    assert!(text.iter().filter(|t| *t == "AMOUNT").count() >= 2);
}

#[test]
fn wrapped_clinical_text_is_not_truncated() {
    let advice = "Give this medicine after food and continue the full course even if the patient feels better before the course is finished. Review after seven days.";
    let mut pdf = PdfReport::new("Wrapped test").expect("document");
    pdf.key_value_wrapped("Advice", advice);
    pdf.table(&["Medicine", "Instructions"], &[vec!["Paracetamol".into(), advice.into()]], &[2.0, 6.0]);
    let rendered = pdf.captured_text().join("\n");
    assert!(!rendered.contains('…'), "clinical text was truncated: {rendered}");
    for word in advice.split_whitespace() {
        assert!(rendered.contains(word), "missing word {word}");
    }
}

/// Column sets of the invoice and finance reports, at their tightest.
#[test]
fn table_cells_and_headings_are_never_cut() {
    let tables: [(&[&str], &[&str], &[f32]); 3] = [
        (
            &["Category", "Description", "Payment", "Amount"],
            &["doctor_fee", "Follow-up consultation, evening clinic", "bank_transfer", "Rs 1,234,567.89"],
            &[2.0, 5.0, 2.0, 2.0],
        ),
        (
            &["Date", "Visits", "Revenue", "Expenses", "Net"],
            &["2026-12-01", "124", "Rs 1,234,567.89", "Rs 234,567.89", "-Rs 1,000,000.00"],
            &[2.0, 1.5, 2.5, 2.5, 2.5],
        ),
        (
            &["ID", "Patient", "Doctor", "Status", "Total"],
            &["12345", "Muhammad Abdul Rehman Siddiqui", "Dr. Ayesha Khan", "in_progress", "Rs 12,345.67"],
            &[1.0, 3.0, 3.0, 2.0, 2.0],
        ),
    ];
    for half_a4 in [false, true] {
        for (headers, cells, widths) in tables {
            let mut pdf = if half_a4 { PdfReport::new_half_a4("Cut test") } else { PdfReport::new("Cut test") }.expect("document");
            let row = cells.iter().map(|cell| cell.to_string()).collect();
            pdf.table(headers, &[row], widths);
            let printed = pdf.captured_text();
            for heading in headers {
                assert!(printed.iter().any(|text| *text == heading.to_uppercase()), "{heading}: {printed:?}");
            }
            for word in cells.iter().flat_map(|cell| cell.split_whitespace()) {
                let word = display(word);
                assert!(printed.iter().any(|text| text.contains(&word)), "{word}: {printed:?}");
            }
            // An amount always stays on one line.
            for amount in cells.iter().filter(|cell| cell.contains("Rs ")) {
                let amount = display(amount);
                assert!(printed.contains(&amount), "{amount}: {printed:?}");
            }
        }
    }
}

#[test]
fn signature_prints_name_and_role() {
    let mut pdf = PdfReport::new("Signed").expect("document");
    pdf.signatures(&[("Dr. Ayesha Khan", "PMDC 12345-P"), ("", "Verified by")]);
    let text = pdf.captured_text();
    assert!(text.iter().any(|t| t == "Dr. Ayesha Khan"));
    assert!(text.iter().any(|t| t == "PMDC 12345-P"));
    assert!(text.iter().any(|t| t == "Verified by"));
}

#[test]
fn every_signature_prints_even_when_they_wrap() {
    let mut pdf = PdfReport::new("Three").expect("document");
    pdf.signatures(&[("", "Surgeon"), ("", "Anaesthetist"), ("", "Nurse")]);
    for role in ["Surgeon", "Anaesthetist", "Nurse"] {
        assert!(pdf.captured_text().iter().any(|t| t == role), "{role}");
    }
}
