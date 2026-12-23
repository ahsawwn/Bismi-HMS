//! 80mm thermal receipt primitives.
//!
//! printpdf 0.7 needs the page height before drawing starts and exposes no text
//! measurement or `set_page_size`. This module therefore records top-based
//! drawing operations during a first pass, then replays them into a document
//! sized to the actual content height. Text is Source Sans 3, measured from the
//! font's own advances, so right-aligned money lines really line up on paper.
//! Strings go through the same typography pass as A4 (dates, `Rs.`).

use std::io::Cursor;
use std::path::{Path, PathBuf};

use chrono::Local;
use printpdf::{Color, IndirectFontRef, Line, Mm, PdfDocument, Point, Rgb};

use crate::errors::AppError;
use crate::reports::pdf::fonts::{font_bytes, text_width_mm};
use crate::reports::pdf::style::Face;
use crate::reports::pdf::typography::display;

pub const THERMAL_WIDTH_MM: f32 = 80.0;
/// 80mm printers usually have an unprintable 4-5mm strip on each side. 6mm
/// keeps every glyph and rule inside the printable area even when Chrome scales
/// the PDF to the driver's paper size.
pub const THERMAL_MARGIN_MM: f32 = 6.0;
pub const THERMAL_CONTENT_WIDTH_MM: f32 = THERMAL_WIDTH_MM - 2.0 * THERMAL_MARGIN_MM;

pub const FONT_BODY: f32 = 8.0;
pub const FONT_SMALL: f32 = 6.5;
pub const FONT_HOSPITAL: f32 = 8.0;
const GRAY: (f32, f32, f32) = (0.42, 0.447, 0.502);

const POINT_TO_MM: f32 = 25.4 / 72.0;
/// Tight but leaves enough room for Source Sans ascenders so rules never touch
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

#[derive(Clone, Debug)]
enum Op {
    Text {
        x_mm: f32,
        y_mm: f32,
        size: f32,
        bold: bool,
        gray: bool,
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
    gray_next: bool,
    /// Developer credit printed last, under the content (`branding_service`).
    credit: Option<String>,
}

/// Credit line: 6 pt, #9CA3AF, centred, 3 mm above the bottom edge.
const CREDIT_SIZE: f32 = 6.0;
const CREDIT_COLOR: (f32, f32, f32) = (0.612, 0.639, 0.686);
/// Extra page height the credit adds so it never covers content.
const CREDIT_EXTRA_MM: f32 = 4.0;
const CREDIT_BOTTOM_MM: f32 = 3.0;

impl ThermalDoc {
    pub fn new(min_height_mm: f32) -> Self {
        Self {
            ops: Vec::new(),
            current_y_mm: THERMAL_MARGIN_MM,
            page_height_mm: min_height_mm.max(MIN_HEIGHT_MM),
            gray_next: false,
            credit: None,
        }
    }

    /// Adds the developer credit under the content; `None` leaves the slip clean.
    pub fn with_credit(mut self, credit: Option<String>) -> Self {
        self.credit = credit.filter(|text| !text.trim().is_empty());
        self
    }

    /// Centred text, wrapped onto more centred lines when it is too wide.
    pub fn draw_centered(&mut self, text: &str, font_size: f32, bold: bool) {
        for line in wrapped_lines(text, font_size, bold, THERMAL_CONTENT_WIDTH_MM) {
            self.push_text(&line, font_size, bold, None);
        }
    }

    /// The hospital name, 8 pt gray, centred: thermal slips are not on letterhead.
    pub fn draw_hospital_name(&mut self, name: &str) {
        self.gray_next = true;
        self.draw_centered(name, FONT_HOSPITAL, false);
        self.gray_next = false;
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
        // Large figures (the 48 pt token) rise above the rule's clearance.
        let rise = (0.72 * font_size * POINT_TO_MM - Self::RULE_CLEARANCE_MM + 0.8).max(0.0);
        self.blank(rise);
        self.push_text(text, font_size, bold, None);
        // The line advance is sized for body text; a large figure needs only its descender.
        self.current_y_mm -= rise;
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
        self.wrap(value, font_size, true, 2.0);
    }

    /// Label at the left margin, value right-aligned inside the safe area, on
    /// one baseline when both fit. A long label wraps and keeps the value on
    /// its last line; a long value wraps right-aligned. Nothing is cut.
    pub fn draw_row(&mut self, left: &str, right: &str, font_size: f32, bold: bool) {
        let half = THERMAL_CONTENT_WIDTH_MM / 2.0;
        let width = |text: &str| measured_width_mm(text, font_size, bold);
        let label_width = width(&display(left));
        let value_width = width(&display(right));
        let room = THERMAL_CONTENT_WIDTH_MM - COLUMN_GAP_MM;
        let (labels, values) = if label_width + value_width <= room {
            (vec![display(left)], vec![display(right)])
        } else {
            let label_room = room - value_width.min(half);
            let labels = wrapped_lines(left, font_size, bold, label_room);
            let widest = labels.iter().map(|line| width(line)).fold(0.0, f32::max);
            (labels, wrapped_lines(right, font_size, bold, room - widest))
        };
        // Short label, long value: start together. Long label: end together.
        let offset = labels.len().saturating_sub(values.len());
        for index in 0..labels.len().max(offset + values.len()) {
            let y_mm = self.current_y_mm;
            if let Some(label) = labels.get(index) {
                self.push_text_at(label, font_size, bold, THERMAL_MARGIN_MM, y_mm);
            }
            if let Some(value) = index.checked_sub(offset).and_then(|at| values.get(at)) {
                let x = THERMAL_WIDTH_MM - THERMAL_MARGIN_MM - width(value);
                self.push_text_at(value, font_size, bold, x, y_mm);
            }
            self.advance(font_size);
        }
    }

    /// Item name on its own line, then quantity and amount together on a
    /// second line. Both lines start well inside the printable area, so the
    /// amount survives printers that clip the right edge.
    pub fn draw_item_row(&mut self, name: &str, qty: &str, amount: &str) {
        self.wrap(name, FONT_BODY, false, 0.0);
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
        for line in wrapped_lines(text, font_size, bold, available) {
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
        let content_height = self
            .page_height_mm
            .max(self.current_y_mm + THERMAL_MARGIN_MM);
        // The credit gets its own 4 mm, so the page grows instead of the
        // credit landing on content; the width stays exactly 80 mm.
        let credit = self.credit.as_deref().map(|text| {
            let value = truncate_to_width(&display(text), CREDIT_SIZE, false, THERMAL_CONTENT_WIDTH_MM);
            let x = (THERMAL_WIDTH_MM - measured_width_mm(&value, CREDIT_SIZE, false)) / 2.0;
            (value, x)
        });
        let height = content_height + if credit.is_some() { CREDIT_EXTRA_MM } else { 0.0 };
        let (document, page, layer) =
            PdfDocument::new("Bismi receipt", Mm(THERMAL_WIDTH_MM), Mm(height), "Content");
        let regular = document.add_external_font(Cursor::new(font_bytes(Face::Regular)))?;
        let bold = document.add_external_font(Cursor::new(font_bytes(Face::Bold)))?;
        let layer_ref = document.get_page(page).get_layer(layer);
        for op in self.ops {
            match op {
                Op::Text {
                    x_mm,
                    y_mm,
                    size,
                    bold: use_bold,
                    gray,
                    value,
                } => {
                    let font: &IndirectFontRef = if use_bold { &bold } else { &regular };
                    let (r, g, b) = if gray { GRAY } else { (0.0, 0.0, 0.0) };
                    layer_ref.set_fill_color(Color::Rgb(Rgb::new(r, g, b, None)));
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
        if let Some((value, x)) = credit {
            let (r, g, b) = CREDIT_COLOR;
            layer_ref.set_fill_color(Color::Rgb(Rgb::new(r, g, b, None)));
            layer_ref.use_text(value, CREDIT_SIZE, Mm(x), Mm(CREDIT_BOTTOM_MM), &regular);
        }
        Ok(document.save_to_bytes()?)
    }

    /// Writes one line at an explicit position without moving the cursor.
    fn push_text_at(&mut self, text: &str, size: f32, bold: bool, x_mm: f32, y_mm: f32) {
        let available = (THERMAL_WIDTH_MM - THERMAL_MARGIN_MM - x_mm).max(10.0);
        let value = truncate_to_width(&display(text), size, bold, available);
        self.ops.push(Op::Text {
            x_mm,
            y_mm,
            size,
            bold,
            gray: self.gray_next,
            value,
        });
    }

    fn push_text(&mut self, text: &str, size: f32, bold: bool, x_mm: Option<f32>) {
        let start = x_mm.unwrap_or(THERMAL_MARGIN_MM);
        let available = (THERMAL_WIDTH_MM - THERMAL_MARGIN_MM - start).max(10.0);
        let value = truncate_to_width(&display(text), size, bold, available);
        let x = x_mm.unwrap_or_else(|| (THERMAL_WIDTH_MM - measured_width_mm(&value, size, bold)) / 2.0);
        self.push_text_at(&value, size, bold, x, self.current_y_mm);
        self.advance(size);
    }

    /// A rule sits on the text baseline's Y, but glyphs rise above the
    /// baseline. 14pt bold caps reach ~3.3mm, so 4mm keeps the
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

/// Source Sans 3 advance width in millimetres at the requested point size.
fn measured_width_mm(text: &str, size: f32, bold: bool) -> f32 {
    text_width_mm(text, if bold { Face::Bold } else { Face::Regular }, size, 0.0)
}

/// A right-aligned value is placed at `edge - width` and re-checked against
/// `edge - x`, which float rounding can make a hair smaller than `width`.
/// Without this slack the last character of a CNIC or phone became ".".
const FIT_TOLERANCE_MM: f32 = 0.05;

/// Clear space between a row's label and its value.
const COLUMN_GAP_MM: f32 = 2.0;

/// Greedy word wrap by measured width; a word wider than the line is split.
fn wrapped_lines(text: &str, size: f32, bold: bool, max_width_mm: f32) -> Vec<String> {
    let fits = |value: &str| measured_width_mm(value, size, bold) <= max_width_mm;
    let text: String = display(text).chars().map(|c| if c.is_whitespace() { ' ' } else { c }).collect();
    if fits(&text) && !text.trim().is_empty() {
        return vec![text];
    }
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() {
            if fits(&format!("{line} {word}")) {
                line = format!("{line} {word}");
                continue;
            }
            lines.push(std::mem::take(&mut line));
        }
        for character in word.chars() {
            if !line.is_empty() && !fits(&format!("{line}{character}")) {
                lines.push(std::mem::take(&mut line));
            }
            line.push(character);
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn truncate_to_width(text: &str, size: f32, bold: bool, max_width_mm: f32) -> String {
    if measured_width_mm(text, size, bold) <= max_width_mm + FIT_TOLERANCE_MM {
        return text.to_owned();
    }
    let mut value = String::new();
    for character in text.chars() {
        let next = format!("{value}{character}");
        if measured_width_mm(&next, size, bold) > max_width_mm - measured_width_mm(".", size, bold) {
            break;
        }
        value = next;
    }
    value.push('.');
    value
}

#[cfg(test)]
#[path = "pdf_thermal_tests.rs"]
mod tests;
