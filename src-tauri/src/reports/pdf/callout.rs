//! A quiet #FAFAF9 band for the one thing a reader must not miss (the
//! follow-up date, a pregnancy caution). A fill, not a border.

use super::draw::baseline;
use super::style::{
    Face, DANGER_BG, DANGER_INK, GRAY, INK, ROW_LINE, SAFE_BG, SAFE_INK, SIZE_BODY, SIZE_SECTION,
    SIZE_SMALL, STRIPE, TRACKING,
};
use super::text::wrap;
use super::typography::display;
use super::PdfReport;

const INSET: f32 = 3.0;

impl PdfReport {
    /// Label (8 pt gray uppercase) above lines of 9.5 pt text on a light band.
    pub fn callout(&mut self, label: &str, lines: &[String]) {
        let width = self.content_width - 2.0 * INSET;
        let wrapped: Vec<String> = lines
            .iter()
            .flat_map(|line| wrap(&display(line), Face::Regular, SIZE_BODY, width))
            .collect();
        let height = 2.0 + 4.5 + wrapped.len() as f32 * ROW_LINE + 2.0;
        self.y.0 -= 3.0;
        self.ensure_space(height);
        let top = self.y.0;
        self.fill(self.margin, top - height, self.content_width, height, STRIPE);
        let x = self.margin + INSET;
        let label = display(label).to_uppercase();
        self.put(&label, Face::Semibold, SIZE_SMALL, x, baseline(top - 2.0, SIZE_SMALL), GRAY, TRACKING);
        for (index, line) in wrapped.iter().enumerate() {
            let line_top = top - 6.5 - index as f32 * ROW_LINE;
            let face = if index == 0 && lines.len() == 1 { Face::Semibold } else { Face::Regular };
            self.put(line, face, SIZE_BODY, x, baseline(line_top, SIZE_BODY), INK, 0.0);
        }
        self.y.0 = top - height - 2.0;
    }

    /// A full-width coloured band for a single safety verdict (screening
    /// clear vs. reactive). Bold, centered, one line.
    pub fn safety_banner(&mut self, ok: bool, text: &str) {
        let (bg, ink) = if ok { (SAFE_BG, SAFE_INK) } else { (DANGER_BG, DANGER_INK) };
        let height = 9.5;
        self.y.0 -= 3.0;
        self.ensure_space(height);
        let top = self.y.0;
        self.fill(self.margin, top - height, self.content_width, height, bg);
        self.put_center(&display(text).to_uppercase(), Face::Bold, SIZE_SECTION, baseline(top - 6.0, SIZE_SECTION), ink);
        self.y.0 = top - height - 2.0;
    }
}
