//! Signature blocks: 60 mm wide, right-aligned, 15 mm above, last page only
//! (they are always the last thing a builder writes).

use super::style::{Face, GRAY, HAIRLINE_PT, INK, RULE, SIGNATURE_GAP, SIGNATURE_WIDTH, SIZE_BODY, SIZE_SMALL};
use super::draw::baseline;
use super::typography::display;
use super::PdfReport;

const BLOCK_GAP: f32 = 10.0;
const BLOCK_HEIGHT: f32 = 10.0;
/// Blocks may narrow to this so three signatures share one row.
const MIN_WIDTH: f32 = 45.0;

impl PdfReport {
    /// One signature: a 0.5 pt line, the name (Semibold 9.5) and the role or
    /// PMDC number (8 pt gray). An empty name leaves a line to sign by hand.
    pub fn signature(&mut self, name: &str, role: &str) {
        self.signatures(&[(name, role)]);
    }

    /// Several signatures side by side, the last at the right margin. More than
    /// fit across wrap onto further rows; every block is printed.
    pub fn signatures(&mut self, blocks: &[(&str, &str)]) {
        if blocks.is_empty() {
            return;
        }
        let room = self.content_width + BLOCK_GAP;
        let shared = room / blocks.len() as f32 - BLOCK_GAP;
        let (width, per_row) = if shared >= SIGNATURE_WIDTH || blocks.len() == 1 {
            (SIGNATURE_WIDTH, blocks.len())
        } else if shared >= MIN_WIDTH {
            (shared, blocks.len())
        } else {
            (SIGNATURE_WIDTH, ((room / (SIGNATURE_WIDTH + BLOCK_GAP)).floor() as usize).max(1))
        };
        let rows = blocks.len().div_ceil(per_row);
        self.ensure_space(rows as f32 * (SIGNATURE_GAP + BLOCK_HEIGHT));
        for row in blocks.chunks(per_row) {
            self.signature_row(row, width);
        }
    }

    fn signature_row(&mut self, blocks: &[(&str, &str)], width: f32) {
        self.y.0 -= SIGNATURE_GAP;
        let line_y = self.y.0;
        let right = self.margin + self.content_width;
        for (index, (name, role)) in blocks.iter().rev().enumerate() {
            let x = right - width - index as f32 * (width + BLOCK_GAP);
            self.hairline(x, x + width, line_y, RULE, HAIRLINE_PT);
            // The name line is kept even when blank, so roles share a baseline.
            let top = line_y - 1.5;
            let name = display(name);
            self.put(&name, Face::Semibold, SIZE_BODY, x, baseline(top, SIZE_BODY), INK, 0.0);
            let top = top - 4.5;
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
