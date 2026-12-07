//! Signature blocks: 60 mm wide, right-aligned, 15 mm above, last page only
//! (they are always the last thing a builder writes).

use super::style::{Face, GRAY, HAIRLINE_PT, INK, RULE, SIGNATURE_GAP, SIGNATURE_WIDTH, SIZE_BODY, SIZE_SMALL};
use super::draw::baseline;
use super::typography::display;
use super::PdfReport;

const BLOCK_GAP: f32 = 10.0;
const BLOCK_HEIGHT: f32 = 10.0;

impl PdfReport {
    /// One signature: a 0.5 pt line, the name (Semibold 9.5) and the role or
    /// PMDC number (8 pt gray). An empty name leaves a line to sign by hand.
    pub fn signature(&mut self, name: &str, role: &str) {
        self.signatures(&[(name, role)]);
    }

    /// Several signatures side by side; the last one sits at the right margin.
    pub fn signatures(&mut self, blocks: &[(&str, &str)]) {
        if blocks.is_empty() {
            return;
        }
        self.ensure_space(SIGNATURE_GAP + BLOCK_HEIGHT);
        self.y.0 -= SIGNATURE_GAP;
        let line_y = self.y.0;
        let right = self.margin + self.content_width;
        let per_row = ((self.content_width + BLOCK_GAP) / (SIGNATURE_WIDTH + BLOCK_GAP)).floor().max(1.0) as usize;
        for (index, (name, role)) in blocks.iter().rev().take(per_row).enumerate() {
            let x = right - SIGNATURE_WIDTH - index as f32 * (SIGNATURE_WIDTH + BLOCK_GAP);
            self.hairline(x, x + SIGNATURE_WIDTH, line_y, RULE, HAIRLINE_PT);
            let mut top = line_y - 1.5;
            let name = display(name);
            if !name.trim().is_empty() {
                self.put(&name, Face::Semibold, SIZE_BODY, x, baseline(top, SIZE_BODY), INK, 0.0);
                top -= 4.5;
            }
            let role = display(role);
            self.put(&role, Face::Regular, SIZE_SMALL, x, baseline(top, SIZE_SMALL), GRAY, 0.0);
        }
        self.y.0 = line_y - BLOCK_HEIGHT;
    }

    /// Kept for older builders: one "Authorised signature" block.
    pub fn signature_lines(&mut self) {
        self.signature("", "Authorised signature");
    }
}
