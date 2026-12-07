//! Money rows: label left, amount right-aligned in tabular Source Sans digits.

use super::draw::baseline;
use super::style::{Face, INK, ROW, SIZE_BODY};
use super::typography::{display, format_pkr};
use super::PdfReport;

/// Same inset as table cells, so totals line up under an amount column.
const INSET: f32 = 1.5;

impl PdfReport {
    /// Label on the left, amount right-aligned and tabular.
    pub fn money_row(&mut self, label: &str, paise: i64) {
        self.amount_row(label, paise, Face::Regular);
    }

    /// The figure a document exists for (total, net pay, balance due), Semibold.
    pub fn money_total(&mut self, label: &str, paise: i64) {
        self.y.0 -= 1.0;
        self.amount_row(label, paise, Face::Semibold);
    }

    fn amount_row(&mut self, label: &str, paise: i64, face: Face) {
        self.ensure_space(ROW);
        let base = baseline(self.y.0, SIZE_BODY);
        let label = display(label);
        let value = display(&format_pkr(paise));
        self.put(&label, face, SIZE_BODY, self.margin + INSET, base, INK, 0.0);
        let right = self.margin + self.content_width - INSET;
        self.put_right(&value, face, SIZE_BODY, right, base, INK, 0.0);
        self.y.0 -= ROW;
    }
}
