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
pub const THERMAL_MARGIN_MM: f32 = 3.0;
pub const THERMAL_CONTENT_WIDTH_MM: f32 = THERMAL_WIDTH_MM - 2.0 * THERMAL_MARGIN_MM;

pub const FONT_TITLE: f32 = 13.0;
pub const FONT_SUBTITLE: f32 = 10.0;
pub const FONT_BODY: f32 = 9.0;
pub const FONT_SMALL: f32 = 7.5;

const POINT_TO_MM: f32 = 25.4 / 72.0;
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

    pub fn draw_divider(&mut self) {
        self.push_rule(false);
    }

    pub fn draw_double_divider(&mut self) {
        self.push_rule(true);
    }

    /// Label at the left margin, value right-aligned against the right margin.
    pub fn draw_row(&mut self, left: &str, right: &str, font_size: f32, bold: bool) {
        self.push_text(left, font_size, bold, Some(THERMAL_MARGIN_MM));
        let right_width = measured_width_mm(right, font_size);
        let x = (THERMAL_WIDTH_MM - THERMAL_MARGIN_MM - right_width).max(THERMAL_MARGIN_MM);
        self.ops.push(Op::Text {
            x_mm: x,
            y_mm: self.current_y_mm,
            size: font_size,
            bold,
            value: truncate_to_width(right, font_size, THERMAL_CONTENT_WIDTH_MM / 2.0),
        });
        self.advance(font_size);
    }

    /// Three-column receipt row: item name, quantity, right-aligned amount.
    pub fn draw_item_row(&mut self, name: &str, qty: &str, amount: &str) {
        let name_width = 48.0;
        let qty_width = 10.0;
        let amount_width = THERMAL_CONTENT_WIDTH_MM - name_width - qty_width;
        self.push_text(
            &truncate_to_width(name, FONT_BODY, name_width),
            FONT_BODY,
            false,
            Some(THERMAL_MARGIN_MM),
        );
        let qty_text = truncate_to_width(qty, FONT_BODY, qty_width);
        self.ops.push(Op::Text {
            x_mm: THERMAL_WIDTH_MM - THERMAL_MARGIN_MM - amount_width - measured_width_mm(&qty_text, FONT_BODY) - 1.0,
            y_mm: self.current_y_mm,
            size: FONT_BODY,
            bold: false,
            value: qty_text,
        });
        let amount_text = truncate_to_width(amount, FONT_BODY, amount_width);
        self.ops.push(Op::Text {
            x_mm: THERMAL_WIDTH_MM - THERMAL_MARGIN_MM - measured_width_mm(&amount_text, FONT_BODY),
            y_mm: self.current_y_mm,
            size: FONT_BODY,
            bold: false,
            value: amount_text,
        });
        self.advance(FONT_BODY);
    }

    /// Greedy word wrap, kept just inside the printable width.
    pub fn draw_paragraph(&mut self, text: &str, font_size: f32) {
        self.draw_indented(text, font_size, 0.0);
    }

    /// Same wrapping with a left indent, used for profile member test lists.
    pub fn draw_indented(&mut self, text: &str, font_size: f32, indent_mm: f32) {
        let available = THERMAL_CONTENT_WIDTH_MM - indent_mm;
        let mut line = String::new();
        for word in text.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && measured_width_mm(&candidate, font_size) > available {
                self.push_text(&line, font_size, false, Some(THERMAL_MARGIN_MM + indent_mm));
                line = word.to_owned();
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            self.push_text(&line, font_size, false, Some(THERMAL_MARGIN_MM + indent_mm));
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
        let height = self.page_height_mm.max(self.current_y_mm + THERMAL_MARGIN_MM);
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
                Op::Rule { y_mm, double } => {
                    draw_rule(&layer_ref, height - y_mm, double);
                }
            }
        }
        Ok(document.save_to_bytes()?)
    }

    fn push_text(&mut self, text: &str, size: f32, bold: bool, x_mm: Option<f32>) {
        let value = truncate_to_width(text, size, THERMAL_CONTENT_WIDTH_MM);
        let x = x_mm.unwrap_or_else(|| {
            (THERMAL_WIDTH_MM - measured_width_mm(&value, size)) / 2.0
        });
        self.ops.push(Op::Text {
            x_mm: x,
            y_mm: self.current_y_mm,
            size,
            bold,
            value,
        });
        self.advance(size);
    }

    fn push_rule(&mut self, double: bool) {
        self.ops.push(Op::Rule {
            y_mm: self.current_y_mm,
            double,
        });
        self.current_y_mm += if double { 3.0 } else { 2.0 };
    }

    fn advance(&mut self, size: f32) {
        self.current_y_mm += size * POINT_TO_MM + 1.8;
    }
}

fn draw_rule(layer: &printpdf::PdfLayerReference, y_mm: f32, double: bool) {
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

fn truncate_to_width(text: &str, size: f32, max_width_mm: f32) -> String {
    if measured_width_mm(text, size) <= max_width_mm {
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
        doc.draw_divider();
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
        assert!(measured_width_mm("iiiiiiiiii", FONT_BODY) < measured_width_mm("WWWWWWWWWW", FONT_BODY));
        let short = truncate_to_width("A very long patient name that will not fit", FONT_BODY, 20.0);
        assert!(measured_width_mm(&short, FONT_BODY) <= 20.0);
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
