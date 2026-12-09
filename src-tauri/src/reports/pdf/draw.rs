//! Low-level drawing: text runs, fills, hairlines, pages and page numbers.
//! Strings reaching `put` have already been through `typography::display`.

use printpdf::{Color, Line, Mm, PdfLayerReference, Point, Rect, Rgb};

use super::fonts::text_width_mm;
use super::style::{Face, Rgb3, CREDIT, GRAY, INK, PT_TO_MM, SIZE_SMALL};
use super::PdfReport;

/// Room taken by the "Continued from page N" line on pages 2+.
pub(super) const CONTINUED_HEIGHT: f32 = 6.0;

fn rgb(color: Rgb3) -> Color {
    Color::Rgb(Rgb::new(color.0, color.1, color.2, None))
}

/// Baseline of a line whose box starts at `top`, for a font of `size` points.
pub(super) fn baseline(top: f32, size: f32) -> f32 {
    top - size * PT_TO_MM * 0.95
}

/// Line advance for running text of `size` points.
pub(super) fn line_height(size: f32) -> f32 {
    size * PT_TO_MM * 1.4
}

impl PdfReport {
    pub(super) fn layer(&self) -> PdfLayerReference {
        self.document.get_page(self.page).get_layer(self.layer)
    }

    /// One run of text at an explicit baseline. Never wraps or truncates.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn put(&mut self, text: &str, face: Face, size: f32, x: f32, base: f32, color: Rgb3, tracking: f32) {
        if text.is_empty() {
            return;
        }
        let font = self.font(face);
        let layer = self.layer();
        layer.begin_text_section();
        layer.set_fill_color(rgb(color));
        layer.set_font(&font, size);
        layer.set_character_spacing(tracking);
        layer.set_text_cursor(Mm(x), Mm(base));
        layer.write_text(text, &font);
        layer.set_character_spacing(0.0);
        layer.end_text_section();
        layer.set_fill_color(rgb(INK));
        #[cfg(test)]
        self.rendered_text.push(text.to_owned());
    }

    /// Text ending exactly at `right` (amounts, page numbers, signatures).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn put_right(&mut self, text: &str, face: Face, size: f32, right: f32, base: f32, color: Rgb3, tracking: f32) {
        let x = right - text_width_mm(text, face, size, tracking) + tracking * PT_TO_MM;
        self.put(text, face, size, x, base, color, tracking);
    }

    pub(super) fn put_center(&mut self, text: &str, face: Face, size: f32, base: f32, color: Rgb3) {
        let x = (self.paper.width - text_width_mm(text, face, size, 0.0)) / 2.0;
        self.put(text, face, size, x, base, color, 0.0);
    }

    pub(super) fn fill(&mut self, x: f32, y: f32, width: f32, height: f32, color: Rgb3) {
        let layer = self.layer();
        layer.set_fill_color(rgb(color));
        layer.add_rect(Rect::new(Mm(x), Mm(y), Mm(x + width), Mm(y + height)));
        layer.set_fill_color(rgb(INK));
    }

    pub(super) fn hairline(&mut self, from: f32, to: f32, y: f32, color: Rgb3, thickness_pt: f32) {
        self.stroke(&[(from, y), (to, y)], false, color, thickness_pt);
    }

    /// An open or closed path through `points` (mm), e.g. a tick box.
    pub(super) fn stroke(&mut self, points: &[(f32, f32)], closed: bool, color: Rgb3, thickness_pt: f32) {
        let layer = self.layer();
        layer.set_outline_color(rgb(color));
        layer.set_outline_thickness(thickness_pt);
        layer.add_line(Line {
            points: points.iter().map(|(x, y)| (Point::new(Mm(*x), Mm(*y)), false)).collect(),
            is_closed: closed,
        });
        layer.set_outline_thickness(1.0);
        layer.set_outline_color(rgb(INK));
    }

    /// Page 2+ starts at the top margin with a quiet "Continued" line.
    pub(super) fn new_page(&mut self) {
        let (page, layer) = self.document.add_page(Mm(self.paper.width), Mm(self.paper.height), "Content");
        self.page = page;
        self.layer = layer;
        self.pages.push((page, layer));
        let top = self.paper.height - self.paper.next_top;
        let text = format!("Continued from page {}", self.pages.len() - 1);
        self.put(&text, Face::Regular, SIZE_SMALL, self.margin, baseline(top, SIZE_SMALL), GRAY, 0.0);
        self.y = Mm(self.page_top());
    }

    /// "Page X of Y", 8 pt gray, centred in the bottom margin, and under it
    /// the developer credit (7 pt A4 / 6 pt A5, #9CA3AF) when one is set.
    pub(super) fn page_footers(&mut self) {
        let credit = self.credit.clone();
        let (credit_size, credit_base) = credit_metrics(self.paper.footer_baseline);
        let total = self.pages.len();
        let (current_page, current_layer) = (self.page, self.layer);
        for (index, (page, layer)) in self.pages.clone().into_iter().enumerate() {
            self.page = page;
            self.layer = layer;
            let text = format!("Page {} of {total}", index + 1);
            let base = self.paper.footer_baseline;
            self.put_center(&text, Face::Regular, SIZE_SMALL, base, GRAY);
            if let Some(credit) = credit.as_deref() {
                self.put_center(credit, Face::Regular, credit_size, credit_base, CREDIT);
            }
        }
        self.page = current_page;
        self.layer = current_layer;
    }
}

/// Size and baseline of the credit: lowest line on the page, clear of the
/// page number's descenders (A4 page number at 8 mm, A5 at 6 mm).
pub(super) fn credit_metrics(footer_baseline: f32) -> (f32, f32) {
    if footer_baseline >= 8.0 {
        (7.0, footer_baseline - 3.8)
    } else {
        (6.0, footer_baseline - 3.0)
    }
}
