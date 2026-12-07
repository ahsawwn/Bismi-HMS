//! Text blocks: title, section headers, label/value rows, paragraphs, money.

use super::draw::{baseline, line_height};
use super::fonts::text_width_mm;
use super::style::*;
use super::text::wrap;
use super::typography::display;
use super::PdfReport;

impl PdfReport {
    /// Hospital name and contact inside page 1's letterhead reserve. Only for
    /// plain paper: callers draw it when `print.show_hospital_header` is on.
    pub fn letterhead(&mut self, hospital: &str, lines: &[String]) {
        let top = self.paper.height - self.paper.next_top;
        let name = display(hospital);
        self.put(&name, Face::Semibold, 14.0, self.margin, baseline(top, 14.0), INK, 0.0);
        let mut y = top - 7.0;
        for line in lines.iter().filter(|line| !line.trim().is_empty()) {
            let text = display(line);
            self.put(&text, Face::Regular, SIZE_SMALL, self.margin, baseline(y, SIZE_SMALL), GRAY, 0.0);
            y -= line_height(SIZE_SMALL);
        }
    }

    /// Hospital name in 8 pt gray, centred: paper that is not on letterhead (A5).
    pub fn hospital_line(&mut self, hospital: &str) {
        let text = display(hospital);
        let base = baseline(self.y.0, SIZE_SMALL);
        self.put_center(&text, Face::Regular, SIZE_SMALL, base, GRAY);
        self.y.0 -= line_height(SIZE_SMALL) + 2.0;
    }

    /// Document title, Bold 16 pt, once on page 1.
    pub fn title(&mut self, text: &str) {
        self.ensure_space(20.0);
        let text = display(text);
        let base = baseline(self.y.0, SIZE_TITLE);
        self.put(&text, Face::Bold, SIZE_TITLE, self.margin, base, INK, 0.0);
        self.y.0 -= line_height(SIZE_TITLE) + 2.0;
    }

    /// Section header: Semibold 11 pt uppercase, tracked. Whitespace, no rules.
    pub fn section(&mut self, text: &str) {
        if !self.at_page_top() {
            self.y.0 -= SECTION_GAP;
        }
        // Room for the header and a little of what follows, so none is left alone.
        self.ensure_space(line_height(SIZE_SECTION) + 18.0);
        let text = display(text).to_uppercase();
        let base = baseline(self.y.0, SIZE_SECTION);
        self.put(&text, Face::Semibold, SIZE_SECTION, self.margin, base, INK, TRACKING);
        self.y.0 -= line_height(SIZE_SECTION) + 1.5;
    }

    /// "LABEL:" in 8 pt gray uppercase, value in 9.5 pt beside it, wrapped.
    pub fn key_value(&mut self, key: &str, value: &str) {
        let label = format!("{}:", display(key).to_uppercase());
        let label_room = text_width_mm(&label, Face::Semibold, SIZE_SMALL, TRACKING) + 3.0;
        let offset = label_room.max(self.paper.label_width);
        let lines = wrap(&display(value), Face::Regular, SIZE_BODY, self.content_width - offset);
        self.ensure_space(ROW);
        let base = baseline(self.y.0, SIZE_BODY);
        self.put(&label, Face::Semibold, SIZE_SMALL, self.margin, base, GRAY, TRACKING);
        for (index, line) in lines.iter().enumerate() {
            if index > 0 && self.ensure_space(ROW_LINE) {
                self.put(&label, Face::Semibold, SIZE_SMALL, self.margin, baseline(self.y.0, SIZE_BODY), GRAY, TRACKING);
            }
            let base = baseline(self.y.0, SIZE_BODY);
            self.put(line, Face::Regular, SIZE_BODY, self.margin + offset, base, INK, 0.0);
            self.y.0 -= if index + 1 == lines.len() { ROW } else { ROW_LINE };
        }
    }

    /// Same as `key_value`; every value wraps under the design system.
    pub fn key_value_wrapped(&mut self, key: &str, value: &str) {
        self.key_value(key, value);
    }

    /// Label-over-value cells in a grid (2 or 3 across), no box or fill.
    pub fn summary_card(&mut self, rows: &[(&str, String)]) {
        let columns = if rows.len() == 3 { 3 } else { 2 };
        let cell = self.content_width / columns as f32;
        if !self.at_page_top() {
            self.y.0 -= 3.0;
        }
        for chunk in rows.chunks(columns) {
            let values: Vec<Vec<String>> = chunk
                .iter()
                .map(|(_, value)| wrap(&display(value), Face::Regular, SIZE_BODY, cell - 4.0))
                .collect();
            let lines = values.iter().map(Vec::len).max().unwrap_or(1);
            let height = 4.5 + lines as f32 * ROW_LINE + 1.5;
            self.ensure_space(height);
            let top = self.y.0;
            for (index, ((label, _), value)) in chunk.iter().zip(values).enumerate() {
                let x = self.margin + index as f32 * cell;
                let label = display(label).to_uppercase();
                self.put(&label, Face::Semibold, SIZE_SMALL, x, baseline(top, SIZE_SMALL), GRAY, TRACKING);
                for (line_index, line) in value.iter().enumerate() {
                    let line_top = top - 4.5 - line_index as f32 * ROW_LINE;
                    self.put(line, Face::Regular, SIZE_BODY, x, baseline(line_top, SIZE_BODY), INK, 0.0);
                }
            }
            self.y.0 = top - height;
        }
        self.y.0 -= 2.0;
    }

    /// Right-aligned status line such as PAID or BALANCE DUE Rs. 500.00. No fill.
    pub fn status_badge(&mut self, text: &str, _paid: bool) {
        self.y.0 -= 2.0;
        self.ensure_space(ROW + 2.0);
        let text = display(text);
        let right = self.margin + self.content_width;
        let base = baseline(self.y.0, SIZE_SECTION);
        self.put_right(&text, Face::Semibold, SIZE_SECTION, right, base, INK, TRACKING);
        self.y.0 -= line_height(SIZE_SECTION) + 2.0;
    }

    /// Body text, 9.5 pt, wrapped to the content width.
    pub fn paragraph(&mut self, text: &str) {
        self.wrapped(text, Face::Regular, SIZE_BODY, INK);
    }

    /// Clinical free text: every word is printed, across as many lines as needed.
    pub fn paragraph_wrapped(&mut self, text: &str) {
        self.paragraph(text);
    }

    /// Small print, 8 pt gray.
    pub fn note(&mut self, text: &str) {
        self.wrapped(text, Face::Regular, SIZE_SMALL, GRAY);
    }

    fn wrapped(&mut self, text: &str, face: Face, size: f32, color: Rgb3) {
        for line in wrap(&display(text), face, size, self.content_width) {
            self.ensure_space(line_height(size));
            let base = baseline(self.y.0, size);
            self.put(&line, face, size, self.margin, base, color, 0.0);
            self.y.0 -= line_height(size);
        }
    }

    pub fn blank(&mut self, mm: f32) {
        self.y.0 -= mm.max(0.0);
    }
}
