use std::io::Cursor;
use std::path::Path;

use printpdf::{
    IndirectFontRef, Line, Mm, PdfDocument, PdfDocumentReference, PdfLayerIndex, PdfLayerReference,
    PdfPageIndex, Point,
};

use crate::errors::AppError;

mod text;

use text::{chars_per_line, wrap_text};

const FONT_BYTES: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans.ttf");
const PAGE_WIDTH: f32 = 210.0;
const PAGE_HEIGHT: f32 = 297.0;
const MARGIN: f32 = 18.0;
const CONTENT_WIDTH: f32 = PAGE_WIDTH - 2.0 * MARGIN;
const TOP: f32 = PAGE_HEIGHT - 18.0;
const BOTTOM: f32 = 20.0;

/// Small, deterministic PDF builder. All text uses the bundled DejaVu font so
/// rupee amounts are always written as plain ASCII `Rs 1,234.56`.
pub struct PdfReport {
    document: PdfDocumentReference,
    page: PdfPageIndex,
    layer: PdfLayerIndex,
    font: IndirectFontRef,
    y: Mm,
    #[cfg(test)]
    rendered_text: Vec<String>,
}

impl PdfReport {
    pub fn new(title: &str) -> Result<Self, AppError> {
        let (document, page, layer) =
            PdfDocument::new(title, Mm(PAGE_WIDTH), Mm(PAGE_HEIGHT), "Content");
        let font = document.add_external_font(Cursor::new(FONT_BYTES))?;
        Ok(Self {
            document,
            page,
            layer,
            font,
            y: Mm(TOP),
            #[cfg(test)]
            rendered_text: Vec::new(),
        })
    }

    /// Hospital letterhead used at the top of every printed report.
    pub fn brand(
        &mut self,
        hospital: &str,
        address: &str,
        phone: &str,
        reg_no: &str,
        gst_no: &str,
    ) {
        self.write(hospital, 16.0);
        if !address.trim().is_empty() {
            self.write(address, 8.0);
        }
        let mut contact = Vec::new();
        if !phone.trim().is_empty() {
            contact.push(format!("Phone: {phone}"));
        }
        if !reg_no.trim().is_empty() {
            contact.push(format!("Reg No: {reg_no}"));
        }
        if !gst_no.trim().is_empty() {
            contact.push(format!("GST: {gst_no}"));
        }
        if !contact.is_empty() {
            self.write(&contact.join("  ·  "), 8.0);
        }
        self.rule();
    }

    pub fn title(&mut self, text: &str) {
        self.write(text, 17.0);
        self.rule();
    }

    pub fn section(&mut self, text: &str) {
        self.ensure_space(12.0);
        self.y.0 -= 3.0;
        self.write(text, 11.0);
    }

    pub fn paragraph(&mut self, text: &str) {
        self.write(text, 8.5);
    }

    /// Clinical free text: every word is emitted, across as many lines as needed.
    pub fn paragraph_wrapped(&mut self, text: &str) {
        let size = 8.5;
        for line in wrap_text(text, chars_per_line(size, CONTENT_WIDTH)) {
            self.write(&line, size);
        }
    }

    pub fn key_value(&mut self, key: &str, value: &str) {
        self.write(&format!("{key}: {value}"), 8.5);
    }

    /// Wrapped value with a hanging indent so later lines stay associated with the key.
    pub fn key_value_wrapped(&mut self, key: &str, value: &str) {
        let size = 8.5;
        let max = chars_per_line(size, CONTENT_WIDTH);
        let prefix = format!("{key}: ");
        let prefix_len = prefix.chars().count();
        if prefix_len + 4 > max {
            self.write(&format!("{key}:"), size);
            for line in wrap_text(value, max) {
                self.write(&line, size);
            }
            return;
        }
        for (index, line) in wrap_text(value, max - prefix_len).into_iter().enumerate() {
            let indent = " ".repeat(prefix_len);
            let rendered = if index == 0 {
                format!("{prefix}{line}")
            } else {
                format!("{indent}{line}")
            };
            self.write(&rendered, size);
        }
    }

    pub fn money_row(&mut self, label: &str, paise: i64) {
        self.write(&format!("{label}: {}", format_pkr(paise)), 8.5);
    }

    pub fn note(&mut self, text: &str) {
        self.write(text, 7.5);
    }

    /// Short rows keep every signature line inside the printable width.
    pub fn signature_lines(&mut self) {
        self.ensure_space(28.0);
        self.paragraph("Prepared by: ______________________");
        self.paragraph("Checked by: ______________________");
        self.paragraph("Approved by: ______________________");
        self.paragraph("Date: ______________________");
    }

    pub fn rule(&mut self) {
        self.ensure_space(4.0);
        let layer = self.layer();
        layer.add_line(Line {
            points: vec![
                (Point::new(Mm(MARGIN), Mm(self.y.0)), false),
                (Point::new(Mm(MARGIN + CONTENT_WIDTH), Mm(self.y.0)), false),
            ],
            is_closed: false,
        });
        self.y.0 -= 5.0;
    }

    /// Columns are given as relative widths; they are scaled to the content width.
    pub fn table(&mut self, headers: &[&str], rows: &[Vec<String>], widths: &[f32]) {
        let positions = column_positions(widths);
        self.write_row(
            headers.iter().map(|value| value.to_string()).collect(),
            &positions,
            8.0,
        );
        self.rule();
        for row in rows {
            self.write_row(row.clone(), &positions, 7.5);
        }
    }

    /// Table variant for clinical cells: each cell wraps within its column.
    pub fn table_wrapped(&mut self, headers: &[&str], rows: &[Vec<String>], widths: &[f32]) {
        let positions = column_positions(widths);
        let size = 7.5;
        self.write_row(
            headers.iter().map(|value| value.to_string()).collect(),
            &positions,
            8.0,
        );
        self.rule();
        for row in rows {
            let cells: Vec<Vec<String>> = row
                .iter()
                .enumerate()
                .map(|(index, cell)| {
                    let width = positions
                        .get(index)
                        .map(|(_, width)| *width)
                        .unwrap_or(CONTENT_WIDTH);
                    wrap_text(cell, chars_per_line(size, (width - 2.0).max(1.0)))
                })
                .collect();
            let height = cells.iter().map(Vec::len).max().unwrap_or(1);
            for line in 0..height {
                self.ensure_space(size + 2.0);
                for (index, cell) in cells.iter().enumerate() {
                    let Some((x, _)) = positions.get(index) else {
                        break;
                    };
                    let rendered = cell.get(line).cloned().unwrap_or_default();
                    self.layer()
                        .use_text(&rendered, size, Mm(*x), Mm(self.y.0), &self.font);
                    #[cfg(test)]
                    self.rendered_text.push(rendered);
                }
                self.y.0 -= size + 2.0;
            }
        }
    }

    pub fn save(self, path: &Path) -> Result<(), AppError> {
        std::fs::write(path, self.into_bytes()?)?;
        Ok(())
    }

    /// Same document without touching the filesystem, for HTTP downloads.
    pub fn into_bytes(self) -> Result<Vec<u8>, AppError> {
        Ok(self.document.save_to_bytes()?)
    }

    #[cfg(test)]
    pub fn captured_text(&self) -> &[String] {
        &self.rendered_text
    }

    fn layer(&self) -> PdfLayerReference {
        self.document.get_page(self.page).get_layer(self.layer)
    }

    fn ensure_space(&mut self, needed: f32) {
        if self.y.0 - needed < BOTTOM {
            let (page, layer) = self
                .document
                .add_page(Mm(PAGE_WIDTH), Mm(PAGE_HEIGHT), "Content");
            self.page = page;
            self.layer = layer;
            self.y.0 = TOP;
        }
    }

    fn write(&mut self, text: &str, size: f32) {
        self.ensure_space(size + 2.0);
        let rendered = fit(text, chars_per_line(size, CONTENT_WIDTH));
        self.layer()
            .use_text(&rendered, size, Mm(MARGIN), Mm(self.y.0), &self.font);
        #[cfg(test)]
        self.rendered_text.push(rendered);
        self.y.0 -= size + 3.0;
    }

    fn write_row(&mut self, cells: Vec<String>, positions: &[(f32, f32)], size: f32) {
        self.ensure_space(size + 2.0);
        for (index, cell) in cells.iter().enumerate() {
            let Some((x, width)) = positions.get(index) else {
                break;
            };
            let max_chars = chars_per_line(size, (width - 2.0).max(1.0)).max(4);
            let rendered = fit(cell, max_chars);
            self.layer()
                .use_text(&rendered, size, Mm(*x), Mm(self.y.0), &self.font);
            #[cfg(test)]
            self.rendered_text.push(rendered);
        }
        self.y.0 -= size + 3.0;
    }
}

fn column_positions(widths: &[f32]) -> Vec<(f32, f32)> {
    let total_width: f32 = widths.iter().sum();
    if total_width <= 0.0 {
        return Vec::new();
    }
    widths
        .iter()
        .scan(MARGIN, |cursor, width| {
            let scaled = CONTENT_WIDTH * width / total_width;
            let start = *cursor;
            *cursor += scaled;
            Some((start, scaled))
        })
        .collect()
}

fn fit(text: &str, max_chars: usize) -> String {
    let clean = text.replace('\n', " ");
    if clean.chars().count() <= max_chars {
        return clean;
    }
    let mut value: String = clean.chars().take(max_chars.saturating_sub(1)).collect();
    value.push('…');
    value
}

/// Integer paisa to a Pakistan-rupee display string, e.g. `Rs 1,234.56`.
pub fn format_pkr(paise: i64) -> String {
    let negative = paise < 0;
    let absolute = paise.unsigned_abs();
    let whole = (absolute / 100).to_string();
    let mut grouped = String::with_capacity(whole.len() + whole.len() / 3);
    for (index, character) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(character);
    }
    let sign = if negative { "-" } else { "" };
    format!("{sign}Rs {grouped}.{:02}", absolute % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_paisa_as_pakistan_rupees() {
        assert_eq!(format_pkr(123_456), "Rs 1,234.56");
        assert_eq!(format_pkr(0), "Rs 0.00");
        assert_eq!(format_pkr(-50), "-Rs 0.50");
    }

    #[test]
    fn builds_pdf_with_bundled_font() {
        let mut pdf = PdfReport::new("Bismi test").expect("document");
        pdf.title("Test report");
        pdf.key_value("Amount", &format_pkr(123_456));
        pdf.table(
            &["Item", "Amount"],
            &[vec!["Consultation".to_string(), format_pkr(30_000)]],
            &[3.0, 2.0],
        );
        let path = std::env::temp_dir().join(format!("bismi-pdf-test-{}.pdf", std::process::id()));
        pdf.save(&path).expect("save");
        let bytes = std::fs::read(&path).expect("read");
        assert!(bytes.starts_with(b"%PDF"));
        assert!(bytes.len() > 1000);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn wrapped_clinical_text_is_not_truncated() {
        let advice = "Give this medicine after food and continue the full course even if the patient feels better before the course is finished. Review after seven days.";
        let mut pdf = PdfReport::new("Wrapped test").expect("document");
        pdf.key_value_wrapped("Advice", advice);
        pdf.table_wrapped(
            &["Medicine", "Instructions"],
            &[vec!["Paracetamol".into(), advice.into()]],
            &[2.0, 6.0],
        );
        let rendered = pdf.captured_text().join("\n");
        assert!(
            !rendered.contains('…'),
            "clinical text was truncated: {rendered}"
        );
        for word in advice.split_whitespace() {
            assert!(rendered.contains(word), "missing word {word}");
        }
    }
}
