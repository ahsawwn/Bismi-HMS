//! The PDF design system in numbers (docs/pdf-design-system.md). Every A4/A5
//! document reads its sizes, colours and spacing from here; change them here.

pub(super) type Rgb3 = (f32, f32, f32);

/// Body text, #111827 — the lab report's ink.
pub(super) const INK: Rgb3 = (0.067, 0.094, 0.153);
/// Labels, small print, footers, #6B7280.
pub(super) const GRAY: Rgb3 = (0.42, 0.447, 0.502);
/// Table header rule and signature lines, #9CA3AF.
pub(super) const RULE: Rgb3 = (0.612, 0.639, 0.686);
/// Developer credit footer, #9CA3AF (same value as `RULE`).
pub(super) const CREDIT: Rgb3 = (0.612, 0.639, 0.686);
/// Alternate table rows, #FAFAF9.
pub(super) const STRIPE: Rgb3 = (0.98, 0.98, 0.976);
/// Safety banner fills: pale green/red bands with a matching dark ink,
/// for the Cross-Match Report's screening-clear / reactive callouts.
pub(super) const SAFE_BG: Rgb3 = (0.875, 0.953, 0.878);
pub(super) const SAFE_INK: Rgb3 = (0.055, 0.408, 0.082);
pub(super) const DANGER_BG: Rgb3 = (0.988, 0.878, 0.878);
pub(super) const DANGER_INK: Rgb3 = (0.616, 0.055, 0.055);

pub(super) const PT_TO_MM: f32 = 25.4 / 72.0;

pub(super) const SIZE_TITLE: f32 = 16.0;
pub(super) const SIZE_SECTION: f32 = 11.0;
pub(super) const SIZE_BODY: f32 = 9.5;
pub(super) const SIZE_SMALL: f32 = 8.0;
/// Uppercase labels and headers are tracked out by this many points.
pub(super) const TRACKING: f32 = 0.3;

pub(super) const ROW: f32 = 5.0;
pub(super) const HEADER_ROW: f32 = 6.0;
/// Extra height for each further line of a wrapped table cell.
pub(super) const ROW_LINE: f32 = 4.2;
pub(super) const SECTION_GAP: f32 = 6.0;
pub(super) const SIGNATURE_GAP: f32 = 15.0;
pub(super) const SIGNATURE_WIDTH: f32 = 60.0;
pub(super) const HAIRLINE_PT: f32 = 0.5;
/// Tables with fewer rows than this are not striped.
pub(super) const STRIPE_FROM_ROWS: usize = 4;

/// The four Source Sans 3 weights bundled with the app. No other font is used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    Regular,
    Semibold,
    Bold,
    Italic,
}

impl Face {
    pub(super) const ALL: [Face; 4] = [Face::Regular, Face::Semibold, Face::Bold, Face::Italic];

    pub(super) fn index(self) -> usize {
        self as usize
    }
}

/// Page geometry. `first_top`/`next_top` are measured from the top edge.
#[derive(Clone, Copy, Debug)]
pub(super) struct Paper {
    pub width: f32,
    pub height: f32,
    pub margin: f32,
    pub first_top: f32,
    pub next_top: f32,
    pub bottom: f32,
    pub footer_baseline: f32,
    /// Width of the label column in label/value rows.
    pub label_width: f32,
    /// Table data size; A5 is one step smaller so amounts stay on one line.
    pub table_size: f32,
}

/// A4 portrait on pre-printed letterhead: page 1 keeps 55 mm free.
pub(super) const A4: Paper = Paper {
    width: 210.0,
    height: 297.0,
    margin: 15.0,
    first_top: 55.0,
    next_top: 15.0,
    bottom: 15.0,
    footer_baseline: 8.0,
    label_width: 34.0,
    table_size: 9.0,
};

/// Half an A4 sheet (A5 portrait), not on letterhead.
pub(super) const A5: Paper = Paper {
    width: 148.0,
    height: 210.0,
    margin: 12.0,
    first_top: 12.0,
    next_top: 12.0,
    bottom: 12.0,
    footer_baseline: 6.0,
    label_width: 28.0,
    table_size: 8.5,
};
