//! A4 / A5 PDF builder. Every document follows docs/pdf-design-system.md:
//! Source Sans 3 only, page 1 of A4 keeps 55 mm free for the pre-printed
//! letterhead, later pages start at 15 mm, and the footer is "Page X of Y"
//! plus, when enabled, the developer credit below it.

use std::io::Cursor;
use std::path::Path;

use printpdf::{IndirectFontRef, Mm, PdfDocument, PdfDocumentReference, PdfLayerIndex, PdfPageIndex};

use crate::errors::AppError;

mod blocks;
mod callout;
mod checklist;
mod draw;
pub mod fonts;
mod image;
mod money;
mod signature;
pub mod style;
mod table;
mod text;
pub mod typography;
#[cfg(test)]
mod tests;

pub use typography::format_pkr;

use style::{Face, Paper, A4, A5};

pub struct PdfReport {
    document: PdfDocumentReference,
    page: PdfPageIndex,
    layer: PdfLayerIndex,
    fonts: [Option<IndirectFontRef>; 4],
    paper: Paper,
    margin: f32,
    content_width: f32,
    /// Top of the next line, in printpdf's bottom-up millimetres.
    y: Mm,
    /// Every page with its content layer, for the footers written at the end.
    pages: Vec<(PdfPageIndex, PdfLayerIndex)>,
    /// Developer credit drawn under the page number (`branding_service`).
    credit: Option<String>,
    #[cfg(test)]
    rendered_text: Vec<String>,
}

impl PdfReport {
    /// A4 portrait on letterhead.
    pub fn new(title: &str) -> Result<Self, AppError> {
        Self::sized(title, A4)
    }

    /// Half of an A4 sheet (A5 portrait) used by the compact invoice layout.
    pub fn new_half_a4(title: &str) -> Result<Self, AppError> {
        Self::sized(title, A5)
    }

    fn sized(title: &str, paper: Paper) -> Result<Self, AppError> {
        let (document, page, layer) =
            PdfDocument::new(title, Mm(paper.width), Mm(paper.height), "Content");
        let regular = document.add_external_font(Cursor::new(fonts::font_bytes(Face::Regular)))?;
        Ok(Self {
            document,
            page,
            layer,
            fonts: [Some(regular), None, None, None],
            paper,
            margin: paper.margin,
            content_width: paper.width - 2.0 * paper.margin,
            y: Mm(paper.height - paper.first_top),
            pages: vec![(page, layer)],
            credit: None,
            #[cfg(test)]
            rendered_text: Vec::new(),
        })
    }

    /// Sets or clears the developer credit footer. `report_service::branded`
    /// sets it from settings; clinical/legal builders clear it.
    pub fn set_credit(&mut self, credit: Option<String>) {
        self.credit = credit.filter(|text| !text.trim().is_empty());
    }

    #[cfg(test)]
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    pub fn save(self, path: &Path) -> Result<(), AppError> {
        std::fs::write(path, self.into_bytes()?)?;
        Ok(())
    }

    /// Same document without touching the filesystem, for HTTP downloads.
    /// Page numbers are written here, once the page count is known.
    pub fn into_bytes(mut self) -> Result<Vec<u8>, AppError> {
        self.page_footers();
        Ok(self.document.save_to_bytes()?)
    }

    #[cfg(test)]
    pub fn captured_text(&self) -> &[String] {
        &self.rendered_text
    }

    /// Test hook: the footers `into_bytes` would write, without saving.
    #[cfg(test)]
    pub fn finish_for_test(&mut self) {
        self.page_footers();
    }

    fn font(&mut self, face: Face) -> IndirectFontRef {
        if self.fonts[face.index()].is_none() {
            let added = self
                .document
                .add_external_font(Cursor::new(fonts::font_bytes(face)))
                .ok();
            self.fonts[face.index()] = added;
        }
        self.fonts[face.index()]
            .clone()
            .or_else(|| self.fonts[0].clone())
            .expect("regular face is embedded at creation")
    }

    /// Content top of the current page (below the reserve or the continued line).
    fn page_top(&self) -> f32 {
        if self.pages.len() == 1 {
            self.paper.height - self.paper.first_top
        } else {
            self.paper.height - self.paper.next_top - draw::CONTINUED_HEIGHT
        }
    }

    fn at_page_top(&self) -> bool {
        self.y.0 >= self.page_top() - 0.01
    }

    /// Starts a new page unless `needed` mm still fit above the bottom margin.
    /// Returns true when a page was added.
    fn ensure_space(&mut self, needed: f32) -> bool {
        if self.y.0 - needed >= self.paper.bottom || self.at_page_top() {
            return false;
        }
        self.new_page();
        true
    }
}

/// Test hook: with `BISMI_PDF_SAMPLES` set to a folder, keeps a copy of a
/// generated PDF there for review (docs/pdf-design-system.md → Checking a change).
#[cfg(test)]
pub fn keep_sample(name: &str, bytes: &[u8]) {
    if let Ok(directory) = std::env::var("BISMI_PDF_SAMPLES") {
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).expect("sample folder");
        std::fs::write(directory.join(format!("{name}.pdf")), bytes).expect("sample");
    }
}
