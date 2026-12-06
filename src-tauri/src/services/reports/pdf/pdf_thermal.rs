//! 80mm thermal receipt primitives.
//!
//! printpdf 0.7 needs the page height before drawing starts and exposes no text
//! measurement or `set_page_size`. This module therefore records top-based
//! drawing operations during a first pass, then replays them into a document
//! sized to the actual content height. Widths use the standard Helvetica AFM
//! advance table so right-aligned money lines really line up on the paper.

use std::path::{Path, PathBuf};

use chrono::Local;
use printpdf::{BuiltinFont, IndirectFontRef, Line, Mm, PdfDocument, Point};

use crate::errors::AppError;

pub const THERMAL_WIDTH_MM: f32 = 80.0;
/// 80mm printers usually have an unprintable 4-5mm strip on each side. 6mm
/// keeps every glyph and rule inside the printable area even when Chrome scales
/// the PDF to the driver's paper size.
pub const THERMAL_MARGIN_MM: f32 = 6.0;
pub const THERMAL_CONTENT_WIDTH_MM: f32 = THERMAL_WIDTH_MM - 2.0 * THERMAL_MARGIN_MM;

pub const FONT_TITLE: f32 = 11.0;
pub const FONT_SUBTITLE: f32 = 8.5;
pub const FONT_BODY: f32 = 8.0;
pub const FONT_SMALL: f32 = 6.5;

const POINT_TO_MM: f32 = 25.4 / 72.0;
/// Tight but leaves enough room for Helvetica ascenders so rules never touch
/// the line above them.
const LINE_GAP_MM: f32 = 0.9;
const MIN_HEIGHT_MM: f32 = 40.0;

/// Generated receipts live beside the database; the desktop opens this path.
pub fn receipt_path(db_path: &Path, prefix: &str, id: i64) -> Result<PathBuf, AppError> {
    let directory = db_path
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .join("prints");
    std::fs::create_dir_all(&directory)?;
    let stamp = Local::now().format("%Y%m%d%H%M%S%3f");
    Ok(directory.join(format!("{prefix}_{id}_{stamp}.pdf")))
}

/// Helvetica advance widths (units per 1000 em) for ASCII 32..=126.
#[rustfmt::skip]
const HELVETICA_WIDTHS: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556,
    1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778,
    667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556,
    333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556,
    556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

#[derive(Clone, Debug)]
enum Op {
    Text {
        x_mm: f32,
        y_mm: f32,
        size: f32,
        bold: bool,
        value: String,
    },
    Rule {
        y_mm: f32,
        double: bool,
        solid: bool,
    },
}

/// Records a thermal document. Coordinates grow downwards from the top edge;
/// `save` flips them into printpdf's bottom-up coordinate system.
pub struct ThermalDoc {
    ops: Vec<Op>,
    current_y_mm: f32,
    page_height_mm: f32,
}

impl ThermalDoc {
    pub fn new(min_height_mm: f32) -> Self {
        Self {
            ops: Vec::new(),
            current_y_mm: THERMAL_MARGIN_MM,
            page_height_mm: min_height_mm.max(MIN_HEIGHT_MM),
        }
    }

    pub fn draw_centered(&mut self, text: &str, font_size: f32, bold: bool) {
        self.push_text(text, font_size, bold, None);
    }

    pub fn draw_double_divider(&mut self) {
        self.push_rule(true);
    }

    /// Single dashed rule between the sections of a slip.
    pub fn draw_dashed_divider(&mut self) {
        self.push_rule(false);
    }

    /// Continuous rule used to frame a headline or a final total.
    pub fn draw_solid_divider(&mut self) {
        self.push_solid_rule();
    }

    /// Small uppercase section label followed by a hairline divider.
    pub fn draw_section(&mut self, text: &str) {
        self.blank(0.5);
        self.push_text(
            &text.to_uppercase(),
            FONT_SMALL,
            true,
            Some(THERMAL_MARGIN_MM),
        );
        self.push_rule(false);
    }

    /// Prominent value framed by solid rules (token number, amount due).
    pub fn draw_emphasis(&mut self, text: &str, font_size: f32, bold: bool) {
        self.blank(0.5);
        self.push_solid_rule();
        self.push_text(text, font_size, bold, None);
        self.push_solid_rule();
        self.blank(0.4);
    }

    /// Label on one line and a full-width value on the next; no truncation to
    /// half the paper, so long patient names survive the 80mm width.
    pub fn draw_label_value(&mut self, label: &str, value: &str, font_size: f32) {
        self.push_text(
            &label.to_uppercase(),
            FONT_SMALL,
            false,
            Some(THERMAL_MARGIN_MM),
        );
        self.push_text(value, font_size, true, Some(THERMAL_MARGIN_MM + 2.0));
    }

    /// Label at the left margin, value right-aligned inside the safe area.
    /// Both halves share one baseline; the cursor advances exactly once.
    pub fn draw_row(&mut self, left: &str, right: &str, font_size: f32, bold: bool) {
        let y_mm = self.current_y_mm;
        let column = THERMAL_CONTENT_WIDTH_MM / 2.0;
        self.push_text_at(
            &truncate_to_width(left, font_size, column),
            font_size,
            bold,
            THERMAL_MARGIN_MM,
            y_mm,
        );
        let right_text = truncate_to_width(right, font_size, column);
        let x = (THERMAL_WIDTH_MM - THERMAL_MARGIN_MM - measured_width_mm(&right_text, font_size))
            .max(THERMAL_MARGIN_MM + column);
        self.push_text_at(&right_text, font_size, bold, x, y_mm);
        self.advance(font_size);
    }

    /// Item name on its own line, then quantity and amount together on a
    /// second line. Both lines start well inside the printable area, so the
    /// amount survives printers that clip the right edge.
    pub fn draw_item_row(&mut self, name: &str, qty: &str, amount: &str) {
        self.push_text(name, FONT_BODY, false, Some(THERMAL_MARGIN_MM));
        let y_mm = self.current_y_mm;
        self.push_text_at(
            &format!("Qty {qty}"),
            FONT_SMALL,
            false,
            THERMAL_MARGIN_MM + 2.0,
            y_mm,
        );
        self.push_text_at(amount, FONT_SMALL, true, THERMAL_MARGIN_MM + 30.0, y_mm);
        self.advance(FONT_SMALL);
    }

    /// Greedy word wrap, kept just inside the printable width.
    pub fn draw_paragraph(&mut self, text: &str, font_size: f32) {
        self.draw_indented(text, font_size, 0.0);
    }

    /// Same wrapping with a left indent, used for profile member test lists.
    pub fn draw_indented(&mut self, text: &str, font_size: f32, indent_mm: f32) {
        self.wrap(text, font_size, false, indent_mm);
    }

    /// Wrapped bold text from the left margin, e.g. an IV fluid on its slip.
    pub fn draw_bold_paragraph(&mut self, text: &str, font_size: f32) {
        self.wrap(text, font_size, true, 0.0);
    }

    fn wrap(&mut self, text: &str, font_size: f32, bold: bool, indent_mm: f32) {
        let available = THERMAL_CONTENT_WIDTH_MM - indent_mm;
        let mut line = String::new();
        for word in text.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && measured_width_mm(&candidate, font_size) > available {
                self.push_text(&line, font_size, bold, Some(THERMAL_MARGIN_MM + indent_mm));
                line = word.to_owned();
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            self.push_text(&line, font_size, bold, Some(THERMAL_MARGIN_MM + indent_mm));
        }
    }

    pub fn blank(&mut self, mm: f32) {
        self.current_y_mm += mm.max(0.0);
    }

    /// Replays the recorded operations into an exactly sized single-page PDF.
    pub fn save(self, dest_path: &Path) -> Result<(), AppError> {
        std::fs::write(dest_path, self.into_bytes()?)?;
        Ok(())
    }

    /// Same document as bytes, for HTTP downloads and previews.
    pub fn into_bytes(self) -> Result<Vec<u8>, AppError> {
        let height = self
            .page_height_mm
            .max(self.current_y_mm + THERMAL_MARGIN_MM);
        let (document, page, layer) =
            PdfDocument::new("Bismi receipt", Mm(THERMAL_WIDTH_MM), Mm(height), "Content");
        let regular = document.add_builtin_font(BuiltinFont::Helvetica)?;
        let bold = document.add_builtin_font(BuiltinFont::HelveticaBold)?;
        let layer_ref = document.get_page(page).get_layer(layer);
        for op in self.ops {
            match op {
                Op::Text {
                    x_mm,
                    y_mm,
                    size,
                    bold: use_bold,
                    value,
                } => {
                    let font: &IndirectFontRef = if use_bold { &bold } else { &regular };
                    layer_ref.use_text(value, size, Mm(x_mm), Mm(height - y_mm), font);
                }
                Op::Rule {
                    y_mm,
                    double,
                    solid,
                } => {
                    draw_rule(&layer_ref, height - y_mm, double, solid);
                }
            }
        }
        Ok(document.save_to_bytes()?)
    }

    /// Writes one line at an explicit position without moving the cursor.
    fn push_text_at(&mut self, text: &str, size: f32, bold: bool, x_mm: f32, y_mm: f32) {
        let available = (THERMAL_WIDTH_MM - THERMAL_MARGIN_MM - x_mm).max(10.0);
        let value = truncate_to_width(text, size, available);
        self.ops.push(Op::Text {
            x_mm,
            y_mm,
            size,
            bold,
            value,
        });
    }

    fn push_text(&mut self, text: &str, size: f32, bold: bool, x_mm: Option<f32>) {
        let start = x_mm.unwrap_or(THERMAL_MARGIN_MM);
        let available = (THERMAL_WIDTH_MM - THERMAL_MARGIN_MM - start).max(10.0);
        let value = truncate_to_width(text, size, available);
        let x = x_mm.unwrap_or_else(|| (THERMAL_WIDTH_MM - measured_width_mm(&value, size)) / 2.0);
        self.push_text_at(&value, size, bold, x, self.current_y_mm);
        self.advance(size);
    }

    /// A rule sits on the text baseline's Y, but glyphs rise above the
    /// baseline. 14pt Helvetica bold caps reach ~3.6mm, so 4mm keeps the
    /// framing rule clear of the token number instead of striking it through.
    const RULE_CLEARANCE_MM: f32 = 4.0;

    fn push_rule(&mut self, double: bool) {
        self.ops.push(Op::Rule {
            y_mm: self.current_y_mm,
            double,
            solid: false,
        });
        self.current_y_mm += Self::RULE_CLEARANCE_MM + if double { 0.6 } else { 0.0 };
    }

    fn push_solid_rule(&mut self) {
        self.ops.push(Op::Rule {
            y_mm: self.current_y_mm,
            double: false,
            solid: true,
        });
        self.current_y_mm += Self::RULE_CLEARANCE_MM;
    }

    fn advance(&mut self, size: f32) {
        self.current_y_mm += size * POINT_TO_MM + LINE_GAP_MM;
    }
}

fn draw_rule(layer: &printpdf::PdfLayerReference, y_mm: f32, double: bool, solid: bool) {
    if solid {
        layer.add_line(Line {
            points: vec![
                (Point::new(Mm(THERMAL_MARGIN_MM), Mm(y_mm)), false),
                (
                    Point::new(Mm(THERMAL_WIDTH_MM - THERMAL_MARGIN_MM), Mm(y_mm)),
                    false,
                ),
            ],
            is_closed: false,
        });
        return;
    }
    let offsets: &[f32] = if double { &[0.0, 1.2] } else { &[0.0] };
    for offset in offsets {
        // Dashed by short segments; printpdf has no dash pattern setter.
        let mut cursor = THERMAL_MARGIN_MM;
        while cursor < THERMAL_WIDTH_MM - THERMAL_MARGIN_MM {
            let end = (cursor + 2.4).min(THERMAL_WIDTH_MM - THERMAL_MARGIN_MM);
            layer.add_line(Line {
                points: vec![
                    (Point::new(Mm(cursor), Mm(y_mm + offset)), false),
                    (Point::new(Mm(end), Mm(y_mm + offset)), false),
                ],
                is_closed: false,
            });
            cursor += 3.4;
        }
    }
}

/// Helvetica advance width in millimetres at the requested point size.
fn measured_width_mm(text: &str, size: f32) -> f32 {
    let units: u32 = text
        .chars()
        .map(|character| match character as u32 {
            32..=126 => HELVETICA_WIDTHS[(character as usize) - 32] as u32,
            _ => 556,
        })
        .sum();
    units as f32 / 1000.0 * size * POINT_TO_MM
}

/// A right-aligned value is placed at `edge - width` and re-checked against
/// `edge - x`, which float rounding can make a hair smaller than `width`.
/// Without this slack the last character of a CNIC or phone became ".".
const FIT_TOLERANCE_MM: f32 = 0.05;

fn truncate_to_width(text: &str, size: f32, max_width_mm: f32) -> String {
    if measured_width_mm(text, size) <= max_width_mm + FIT_TOLERANCE_MM {
        return text.to_owned();
    }
    let mut value = String::new();
    for character in text.chars() {
        let next = format!("{value}{character}");
        if measured_width_mm(&next, size) > max_width_mm - measured_width_mm(".", size) {
            break;
        }
        value = next;
    }
    value.push('.');
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thermal_doc_produces_an_80mm_page() {
        let mut doc = ThermalDoc::new(75.0);
        doc.draw_double_divider();
        doc.draw_centered("BISMI COMPLEX HOSPITAL", FONT_TITLE, true);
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
            measured_width_mm("iiiiiiiiii", FONT_BODY) < measured_width_mm("WWWWWWWWWW", FONT_BODY)
        );
        let short = truncate_to_width(
            "A very long patient name that will not fit",
            FONT_BODY,
            20.0,
        );
        assert!(measured_width_mm(&short, FONT_BODY) <= 20.0);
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
            assert!(*x + measured_width_mm(value, *size) <= THERMAL_WIDTH_MM - THERMAL_MARGIN_MM);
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
            assert_eq!(printed[1], value);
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
        doc.draw_centered("BISMI COMPLEX HOSPITAL", FONT_TITLE, true);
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
                    // Helvetica cap height ~0.72em above the baseline; the
                    // descender reaches ~0.21em below it.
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
        doc.draw_centered("Bismi", FONT_TITLE, true);
        let path = std::env::temp_dir().join(format!("bismi-thermal-{}.pdf", std::process::id()));
        doc.save(&path).expect("save");
        assert!(std::fs::metadata(&path).expect("metadata").len() > 100);
        std::fs::remove_file(path).ok();
    }
}
