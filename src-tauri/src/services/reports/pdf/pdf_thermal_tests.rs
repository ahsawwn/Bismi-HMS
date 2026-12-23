//! Tests for the 80 mm thermal PDF primitives.

use super::*;

#[test]
fn thermal_doc_produces_an_80mm_page() {
    let mut doc = ThermalDoc::new(75.0);
    doc.draw_double_divider();
    doc.draw_centered("BISMI COMPLEX HOSPITAL", 11.0, true);
    doc.draw_double_divider();
    doc.draw_row("Token No.", "T-042", FONT_BODY, true);
    doc.draw_item_row("Consultation fee", "1", "Rs 500.00");
    doc.draw_paragraph("Please wait until called.", FONT_BODY);
    let bytes = doc.into_bytes().expect("bytes");
    assert!(bytes.starts_with(b"%PDF"));
    let text = String::from_utf8_lossy(&bytes);
    // printpdf writes the MediaBox in points: 80 mm = 226.7717 pt.
    assert!(text.contains("/MediaBox[0 0 226.77"));
}

#[test]
fn widths_and_truncation_stay_inside_the_paper() {
    assert!(
        measured_width_mm("iiiiiiiiii", FONT_BODY, false) < measured_width_mm("WWWWWWWWWW", FONT_BODY, false)
    );
    let short = truncate_to_width(
        "A very long patient name that will not fit",
        FONT_BODY,
        false,
        20.0,
    );
    assert!(measured_width_mm(&short, FONT_BODY, false) <= 20.0);
}

#[test]
fn row_shares_a_baseline_and_stays_inside_the_printable_area() {
    let mut doc = ThermalDoc::new(50.0);
    doc.draw_row("Date", "2026-11-29", FONT_SMALL, false);
    let lines: Vec<_> = doc
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Text {
                x_mm,
                y_mm,
                size,
                value,
                ..
            } => Some((*x_mm, *y_mm, *size, value.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].1, lines[1].1);
    for (x, _, size, value) in &lines {
        assert!(*x >= THERMAL_MARGIN_MM);
        assert!(*x + measured_width_mm(value, *size, false) <= THERMAL_WIDTH_MM - THERMAL_MARGIN_MM);
    }
}

#[test]
fn right_aligned_values_that_fit_are_never_cut() {
    for value in ["42101-1234567-1", "0300-1234567", "06 Dec 2026", "Rs 1,234.56"] {
        let mut doc = ThermalDoc::new(50.0);
        doc.draw_row("CNIC", value, FONT_SMALL, false);
        let printed: Vec<String> = doc
            .ops
            .iter()
            .filter_map(|op| match op {
                Op::Text { value, .. } => Some(value.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(printed[1], display(value));
    }
}

#[test]
fn section_rule_sits_below_its_label() {
    let mut doc = ThermalDoc::new(50.0);
    doc.draw_section("Patient");
    let label_y = match &doc.ops[0] {
        Op::Text { y_mm, .. } => *y_mm,
        _ => panic!("section label missing"),
    };
    let rule_y = match &doc.ops[1] {
        Op::Rule { y_mm, .. } => *y_mm,
        _ => panic!("section rule missing"),
    };
    assert!(rule_y > label_y + 1.0);
}

#[test]
fn no_rule_crosses_text_glyphs() {
    let mut doc = ThermalDoc::new(50.0);
    doc.draw_double_divider();
    doc.draw_centered("BISMI COMPLEX HOSPITAL", 11.0, true);
    doc.draw_double_divider();
    doc.draw_section("Your token");
    doc.draw_emphasis("T-001", 14.0, true);
    doc.draw_row("Date", "28 Nov 2026", FONT_SMALL, false);
    doc.draw_section("Patient");
    doc.draw_label_value("Name", "John Doe", FONT_BODY);
    doc.draw_solid_divider();

    let spans: Vec<(f32, f32)> = doc
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Text { y_mm, size, .. } => Some((
                // Cap height ~0.72em above the baseline; the descender
                // reaches ~0.21em below it.
                y_mm - 0.72 * size * POINT_TO_MM,
                y_mm + 0.21 * size * POINT_TO_MM,
            )),
            _ => None,
        })
        .collect();
    for op in &doc.ops {
        if let Op::Rule { y_mm, .. } = op {
            for (top, bottom) in &spans {
                assert!(
                    *y_mm <= *top || *y_mm >= *bottom,
                    "rule at {y_mm} crosses text spanning {top}..{bottom}"
                );
            }
        }
    }
}

#[test]
fn saves_to_disk() {
    let mut doc = ThermalDoc::new(50.0);
    doc.draw_centered("Bismi", 11.0, true);
    let path = std::env::temp_dir().join(format!("bismi-thermal-{}.pdf", std::process::id()));
    doc.save(&path).expect("save");
    assert!(std::fs::metadata(&path).expect("metadata").len() > 100);
    std::fs::remove_file(path).ok();
}

fn printed(doc: &ThermalDoc) -> Vec<(f32, f32, String)> {
    doc.ops
        .iter()
        .filter_map(|op| match op {
            Op::Text { x_mm, y_mm, size, bold, value, .. } => {
                assert!(*x_mm >= THERMAL_MARGIN_MM - 0.01);
                assert!(x_mm + measured_width_mm(value, *size, *bold) <= THERMAL_WIDTH_MM - THERMAL_MARGIN_MM + 0.1);
                Some((*x_mm, *y_mm, value.clone()))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn long_text_wraps_instead_of_being_cut() {
    let long = "Muhammad Abdullah Khan Niazi of Rawalpindi Cantonment, Mohallah Qasimabad, Street Number 14";
    let squash = |lines: Vec<(f32, f32, String)>| lines.into_iter().map(|line| line.2).collect::<String>().replace(' ', "");
    let mut centred = ThermalDoc::new(50.0);
    centred.draw_centered(long, FONT_BODY, false);
    assert_eq!(squash(printed(&centred)), long.replace(' ', ""));
    let mut value = ThermalDoc::new(50.0);
    value.draw_row("", long, FONT_BODY, false);
    assert_eq!(squash(printed(&value)), long.replace(' ', ""));
    let mut item = ThermalDoc::new(50.0);
    item.draw_item_row(long, "1", "Rs 5.00");
    assert!(squash(printed(&item)).starts_with(&long.replace(' ', "")));
}

#[test]
fn a_long_label_keeps_the_amount_on_its_last_line() {
    let mut doc = ThermalDoc::new(50.0);
    doc.draw_row(&"Thyroid Stimulating Hormone ".repeat(4), "Rs 1,800.00", FONT_BODY, false);
    let lines = printed(&doc);
    let amount = lines.last().expect("amount");
    assert_eq!(amount.2, "Rs. 1,800.00");
    let label = &lines[lines.len() - 2];
    assert!(lines.len() > 2 && label.1 == amount.1);
}
