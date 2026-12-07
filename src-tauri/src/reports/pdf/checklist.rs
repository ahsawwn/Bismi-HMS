//! Tick-box lists (the WHO surgical safety checklist): a 3 mm box per item,
//! ticked when done, on 5 mm rows striped like a table.

use super::draw::baseline;
use super::style::{Face, HAIRLINE_PT, INK, ROW, ROW_LINE, SIZE_BODY, STRIPE, STRIPE_FROM_ROWS};
use super::text::wrap;
use super::typography::display;
use super::PdfReport;

const BOX: f32 = 3.0;
const TEXT_X: f32 = 8.0;

impl PdfReport {
    pub fn checklist(&mut self, items: &[(&str, bool)]) {
        let striped = items.len() >= STRIPE_FROM_ROWS;
        for (index, (label, done)) in items.iter().enumerate() {
            let lines = wrap(&display(label), Face::Regular, SIZE_BODY, self.content_width - TEXT_X);
            let height = ROW + (lines.len() - 1) as f32 * ROW_LINE;
            self.ensure_space(height);
            let top = self.y.0;
            if striped && index % 2 == 1 {
                self.fill(self.margin, top - height, self.content_width, height, STRIPE);
            }
            let (x, y) = (self.margin + 1.5, top - 1.0 - BOX);
            self.stroke(&[(x, y), (x + BOX, y), (x + BOX, y + BOX), (x, y + BOX)], true, INK, HAIRLINE_PT);
            if *done {
                let tick = [(x + 0.6, y + 1.5), (x + 1.3, y + 0.6), (x + 2.5, y + 2.5)];
                self.stroke(&tick, false, INK, 1.0);
            }
            for (line, text) in lines.iter().enumerate() {
                let base = baseline(top - 0.8 - line as f32 * ROW_LINE, SIZE_BODY);
                self.put(text, Face::Regular, SIZE_BODY, self.margin + TEXT_X, base, INK, 0.0);
            }
            self.y.0 = top - height;
        }
        self.y.0 -= 1.5;
    }
}
