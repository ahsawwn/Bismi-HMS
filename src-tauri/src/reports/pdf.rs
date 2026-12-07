use std::io::Cursor;
use std::path::Path;

use printpdf::{
    Color, IndirectFontRef, Line, Mm, PdfDocument, PdfDocumentReference, PdfLayerIndex,
    PdfLayerReference, PdfPageIndex, Point, Rect, Rgb,
};

use crate::errors::AppError;

mod image;
mod text;

use text::{chars_per_line, wrap_text};

const FONT_BYTES: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans.ttf");
const PAGE_WIDTH: f32 = 210.0;
const PAGE_HEIGHT: f32 = 297.0;
const MARGIN: f32 = 18.0;
/// `chars_per_line` takes 0.52 mm per point; DejaVu Sans averages 0.64 em.
const FITTED_SCALE: f32 = 0.64 * 0.3528 / 0.52;
/// How far a table row's shading reaches above its text baseline, in mm.
const ROW_ABOVE_BASELINE: f32 = 5.6;
const TOP: f32 = PAGE_HEIGHT - 18.0;
const BOTTOM: f32 = 20.0;

const INK: (f32, f32, f32) = (0.09, 0.16, 0.24);
const ACCENT: (f32, f32, f32) = (0.05, 0.35, 0.46);
const PALE: (f32, f32, f32) = (0.92, 0.96, 0.97);
const WHITE: (f32, f32, f32) = (1.0, 1.0, 1.0);

/// Small, deterministic PDF builder. All text uses the bundled DejaVu font so
/// rupee amounts are always written as plain ASCII `Rs 1,234.56`.
pub struct PdfReport {
    document: PdfDocumentReference,
    page: PdfPageIndex,
    layer: PdfLayerIndex,
    font: IndirectFontRef,
    page_width: f32,
    page_height: f32,
    margin: f32,
    content_width: f32,
    top: f32,
    bottom: f32,
    y: Mm,
    /// Every page with its content layer, for footers written at the end.
    pages: Vec<(PdfPageIndex, PdfLayerIndex)>,
    #[cfg(test)]
    rendered_text: Vec<String>,
}

impl PdfReport {
    pub fn new(title: &str) -> Result<Self, AppError> {
        Self::sized(title, PAGE_WIDTH, PAGE_HEIGHT, MARGIN, TOP, BOTTOM)
    }

    /// Half of an A4 sheet (A5 portrait) used by the compact invoice layout.
    pub fn new_half_a4(title: &str) -> Result<Self, AppError> {
        Self::sized(title, 148.0, 210.0, 11.0, 198.0, 11.0)
    }

    fn sized(
        title: &str,
        page_width: f32,
        page_height: f32,
        margin: f32,
        top: f32,
        bottom: f32,
    ) -> Result<Self, AppError> {
        let (document, page, layer) =
            PdfDocument::new(title, Mm(page_width), Mm(page_height), "Content");
        let font = document.add_external_font(Cursor::new(FONT_BYTES))?;
        Ok(Self {
            document,
            page,
            layer,
            font,
            page_width,
            page_height,
            content_width: page_width - 2.0 * margin,
            margin,
            top,
            bottom,
            y: Mm(top),
            pages: vec![(page, layer)],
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
        self.header_band(hospital, 15.0);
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
        self.accent_rule();
        self.blank(2.0);
    }

    pub fn title(&mut self, text: &str) {
        self.ensure_space(16.0);
        self.write_colored(text, 15.0, ACCENT);
        // The rule runs below the letters' descenders.
        self.y.0 -= 2.5;
        self.rule();
    }

    pub fn section(&mut self, text: &str) {
        // Room for a table heading and its first row, so no title is left alone.
        self.ensure_space(38.0);
        self.y.0 -= 3.0;
        self.fill_rect(self.margin, self.y.0 - 1.7, 1.6, 6.0, ACCENT);
        self.write_colored_at(text, 10.5, self.margin + 4.0, INK);
        self.blank(6.5);
    }

    /// Soft card for summary values, used by invoices and clinical reports.
    pub fn summary_card(&mut self, rows: &[(&str, String)]) {
        let height = rows.len() as f32 * 10.0 + 2.0;
        self.ensure_space(height + 4.0);
        let top = self.y.0 + 3.0;
        self.fill_rect(self.margin, top - height, self.content_width, height, PALE);
        self.y.0 = top - 7.0;
        for (label, value) in rows {
            self.write_at(&format!("{label}: {value}"), 8.0, self.margin + 3.0, INK);
            self.y.0 -= 10.0;
        }
        self.y.0 = top - height - 3.0;
    }

    /// Small right-aligned status pill such as PAID or DUE Rs 500.00.
    pub fn status_badge(&mut self, text: &str, paid: bool) {
        self.ensure_space(14.0);
        let color = if paid { ACCENT } else { INK };
        let width = (text_width(text, 8.0) + 10.0).min(self.content_width);
        let x = self.margin + self.content_width - width;
        self.fill_rect(x, self.y.0 - 3.0, width, 8.0, color);
        self.write_colored_at(text, 8.0, x + 5.0, WHITE);
        self.y.0 -= 14.0;
    }

    pub fn paragraph(&mut self, text: &str) {
        self.write(text, 8.5);
    }

    /// Clinical free text: every word is emitted, across as many lines as needed.
    pub fn paragraph_wrapped(&mut self, text: &str) {
        let size = 8.5;
        for line in wrap_text(
            text,
            chars_per_line(size * FITTED_SCALE, self.content_width),
        ) {
            self.write(&line, size);
        }
    }

    pub fn key_value(&mut self, key: &str, value: &str) {
        self.write(&format!("{key}: {value}"), 8.5);
    }

    /// Wrapped value with a hanging indent so later lines stay associated with the key.
    pub fn key_value_wrapped(&mut self, key: &str, value: &str) {
        let size = 8.5;
        let max = chars_per_line(size * FITTED_SCALE, self.content_width);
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
        self.ensure_space(12.0);
        let value = format_pkr(paise);
        self.write_at(label, 8.5, self.margin, INK);
        let value_x = self.margin + self.content_width - text_width(&value, 8.5);
        self.write_at(&value, 8.5, value_x, INK);
        self.y.0 -= 11.5;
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
        self.ensure_space(5.0);
        let layer = self.layer();
        layer.add_line(Line {
            points: vec![
                (Point::new(Mm(self.margin), Mm(self.y.0)), false),
                (
                    Point::new(Mm(self.margin + self.content_width), Mm(self.y.0)),
                    false,
                ),
            ],
            is_closed: false,
        });
        self.y.0 -= 5.0;
    }

    fn accent_rule(&mut self) {
        self.ensure_space(5.0);
        self.fill_rect(self.margin, self.y.0 - 1.0, self.content_width, 1.2, ACCENT);
        self.y.0 -= 4.0;
    }

    /// "{label} · Page 2 of 3" in the bottom margin of every page. Call last.
    pub fn page_footers(&mut self, label: &str) {
        let total = self.pages.len();
        for (index, (page, layer)) in self.pages.clone().into_iter().enumerate() {
            let text = format!("{label} · Page {} of {total}", index + 1);
            let layer = self.document.get_page(page).get_layer(layer);
            layer.use_text(&text, 7.0, Mm(self.margin), Mm(self.bottom - 10.0), &self.font);
            #[cfg(test)]
            self.rendered_text.push(text);
        }
    }

    pub fn blank(&mut self, mm: f32) {
        self.y.0 -= mm.max(0.0);
    }

    fn header_band(&mut self, text: &str, size: f32) {
        self.ensure_space(size + 14.0);
        let top = self.y.0 + 8.0;
        self.fill_rect(
            self.margin - 4.0,
            top - 16.0,
            self.content_width + 8.0,
            16.0,
            ACCENT,
        );
        self.write_colored_at(text, size, self.margin, WHITE);
        self.y.0 = top - 20.0;
    }

    /// Columns are given as relative widths; they are scaled to the content width.
    /// Cells wrap within their column, so no text or amount is cut off.
    pub fn table(&mut self, headers: &[&str], rows: &[Vec<String>], widths: &[f32]) {
        let positions = self.column_positions(widths);
        let size = 7.5;
        self.table_header(headers, &positions);
        for (index, row) in rows.iter().enumerate() {
            let cells: Vec<Vec<String>> = row
                .iter()
                .enumerate()
                .map(|(index, cell)| {
                    let width = positions
                        .get(index)
                        .map(|(_, width)| *width)
                        .unwrap_or(self.content_width);
                    wrap_text(
                        cell,
                        chars_per_line(size * FITTED_SCALE, (width - 2.0).max(1.0)),
                    )
                })
                .collect();
            let lines = cells.iter().map(Vec::len).max().unwrap_or(1);
            let height = lines as f32 * (size + 2.0);
            // A row moves to the next page whole, with its shading, if it fits there.
            let fits = height <= self.top - self.bottom;
            self.ensure_space(if fits { height } else { size + 2.0 });
            self.fill_rect(
                self.margin,
                self.y.0 + ROW_ABOVE_BASELINE - height,
                self.content_width,
                height,
                if index % 2 == 1 { PALE } else { WHITE },
            );
            for line in 0..lines {
                self.ensure_space(size + 2.0);
                for (column_index, cell) in cells.iter().enumerate() {
                    let Some((x, _)) = positions.get(column_index) else {
                        break;
                    };
                    let rendered = cell.get(line).cloned().unwrap_or_default();
                    self.write_colored_at(&rendered, size, *x, INK);
                }
                self.y.0 -= size + 2.0;
            }
        }
    }

    fn table_header(&mut self, headers: &[&str], positions: &[(f32, f32)]) {
        // The heading and at least one row stay together.
        self.ensure_space(28.0);
        let top = self.y.0;
        self.fill_rect(self.margin, top - 10.0, self.content_width, 10.0, ACCENT);
        self.y.0 = top - 6.0;
        let values: Vec<String> = headers.iter().map(|value| value.to_string()).collect();
        self.write_row(values, positions, 8.0, WHITE);
        self.y.0 = top - 10.0 - ROW_ABOVE_BASELINE;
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
        if self.y.0 - needed < self.bottom {
            let (page, layer) =
                self.document
                    .add_page(Mm(self.page_width), Mm(self.page_height), "Content");
            self.page = page;
            self.layer = layer;
            self.pages.push((page, layer));
            self.y.0 = self.top;
        }
    }

    fn write(&mut self, text: &str, size: f32) {
        self.write_colored_at(text, size, self.margin, INK);
        self.y.0 -= size + 3.0;
    }

    fn write_at(&mut self, text: &str, size: f32, x: f32, color: (f32, f32, f32)) {
        self.write_colored_at(text, size, x, color);
    }

    fn write_colored(&mut self, text: &str, size: f32, color: (f32, f32, f32)) {
        self.write_colored_at(text, size, self.margin, color);
    }

    fn write_colored_at(&mut self, text: &str, size: f32, x: f32, color: (f32, f32, f32)) {
        self.ensure_space(size + 2.0);
        let room = (self.content_width - (x - self.margin)).max(1.0);
        // Right-aligned amounts use up the room exactly.
        let rendered = if text_width(text, size) <= room + 0.1 {
            text.replace('\n', " ")
        } else {
            fit(text, chars_per_line(size * FITTED_SCALE, room))
        };
        self.layer().set_fill_color(rgb(color));
        self.layer()
            .use_text(&rendered, size, Mm(x), Mm(self.y.0), &self.font);
        self.layer().set_fill_color(rgb(INK));
        #[cfg(test)]
        self.rendered_text.push(rendered);
    }

    fn fill_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: (f32, f32, f32)) {
        self.layer().set_fill_color(rgb(color));
        self.layer()
            .add_rect(Rect::new(Mm(x), Mm(y), Mm(x + width), Mm(y + height)));
        self.layer().set_fill_color(rgb(INK));
    }

    fn column_positions(&self, widths: &[f32]) -> Vec<(f32, f32)> {
        let total_width: f32 = widths.iter().sum();
        if total_width <= 0.0 {
            return Vec::new();
        }
        widths
            .iter()
            .scan(self.margin, |cursor, width| {
                let scaled = self.content_width * width / total_width;
                let start = *cursor;
                *cursor += scaled;
                Some((start, scaled))
            })
            .collect()
    }

    fn write_row(
        &mut self,
        cells: Vec<String>,
        positions: &[(f32, f32)],
        size: f32,
        color: (f32, f32, f32),
    ) {
        self.ensure_space(size + 2.0);
        for (index, cell) in cells.iter().enumerate() {
            let Some((x, width)) = positions.get(index) else {
                break;
            };
            let max_chars = chars_per_line(size * FITTED_SCALE, (width - 2.0).max(1.0)).max(4);
            let rendered = fit(cell, max_chars);
            self.write_colored_at(&rendered, size, *x, color);
        }
        self.y.0 -= size + 3.0;
    }
}

fn rgb(color: (f32, f32, f32)) -> Color {
    Color::Rgb(Rgb::new(color.0, color.1, color.2, None))
}

/// Width in mm from DejaVu Sans advances; exact for amounts, close for the rest.
fn text_width(text: &str, size: f32) -> f32 {
    let em: f32 = text
        .chars()
        .map(|character| match character {
            '0'..='9' => 0.636,
            '.' | ',' | ' ' => 0.3179,
            '-' => 0.361,
            'R' => 0.695,
            's' => 0.521,
            _ => 0.7,
        })
        .sum();
    em * size * 0.3528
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
        pdf.table(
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

    /// Column sets of the invoice and finance reports, at their tightest.
    #[test]
    fn table_cells_and_headings_are_never_cut() {
        let tables: [(&[&str], &[&str], &[f32]); 3] = [
            (
                &["Category", "Description", "Payment", "Amount"],
                &[
                    "doctor_fee",
                    "Follow-up consultation, evening clinic",
                    "bank_transfer",
                    "Rs 1,234,567.89",
                ],
                &[2.0, 5.0, 2.0, 2.0],
            ),
            (
                &["Date", "Visits", "Revenue", "Expenses", "Net"],
                &[
                    "2026-12-01",
                    "124",
                    "Rs 1,234,567.89",
                    "Rs 234,567.89",
                    "-Rs 1,000,000.00",
                ],
                &[2.0, 1.5, 2.5, 2.5, 2.5],
            ),
            (
                &["ID", "Patient", "Doctor", "Status", "Total"],
                &[
                    "12345",
                    "Muhammad Abdul Rehman Siddiqui",
                    "Dr. Ayesha Khan",
                    "in_progress",
                    "Rs 12,345.67",
                ],
                &[1.0, 3.0, 3.0, 2.0, 2.0],
            ),
        ];
        for half_a4 in [false, true] {
            for (headers, cells, widths) in tables {
                let mut pdf = match half_a4 {
                    true => PdfReport::new_half_a4("Cut test"),
                    false => PdfReport::new("Cut test"),
                }
                .expect("document");
                let row = cells.iter().map(|cell| cell.to_string()).collect();
                pdf.table(headers, &[row], widths);
                let printed = pdf.captured_text();
                assert!(
                    !printed.iter().any(|text| text.contains('…')),
                    "{printed:?}"
                );
                for heading in headers {
                    assert!(
                        printed.iter().any(|text| text == heading),
                        "{heading}: {printed:?}"
                    );
                }
                for word in cells.iter().flat_map(|cell| cell.split_whitespace()) {
                    let whole = half_a4 || printed.iter().any(|text| text.contains(word));
                    assert!(whole, "{word}: {printed:?}");
                }
                // An amount stays on one line on A4.
                let amounts = cells.iter().filter(|cell| cell.contains("Rs "));
                for amount in amounts.filter(|_| !half_a4) {
                    assert!(
                        printed.iter().any(|text| text == amount),
                        "{amount}: {printed:?}"
                    );
                }
            }
        }
    }
}
