// The PDF design system for pdfme templates (docs/pdf-design-system.md). The
// Rust builder reads the same numbers from src-tauri/src/reports/pdf/style.rs.
export const REGULAR = "SourceSans";
export const SEMIBOLD = "SourceSansSemibold";
export const BOLD = "SourceSansBold";
export const ITALIC = "SourceSansItalic";

export const INK = "#111827";
export const GRAY = "#6B7280";
export const RULE = "#9CA3AF";
export const STRIPE = "#FAFAF9";

// Flag colours, reused verbatim from the existing palette (never invent a new
// hue here): amber matches the "warning" sRGB already documented for the app
// (docs/mobile-design-system.md), red matches the lab report's own "high"
// severity colour (src/shared/lib/labReport/row.ts FLAG_COLORS.high). The
// *_FILL tints are the same hue family, lightened for a box background —
// there is no existing solid fill of either colour to reuse verbatim.
export const AMBER = "#F59E0B";
export const AMBER_FILL = "#FFFBEB";
export const RED = "#B91C1C";
export const RED_FILL = "#FEF2F2";

export const SIZE = { title: 16, section: 11, body: 9.5, table: 9, small: 8 };
export const TRACKING = 0.3;
/** 0.5 pt in mm, for header rules and signature lines. */
export const HAIRLINE = 0.176;

/** A4: page 1 keeps 55 mm for the letterhead; later pages start at 15 mm. */
export const A4 = { width: 210, height: 297, left: 15, width_: 180, reserve: 55, top: 15, bottom: 15, footerY: 286 };
export const A5 = { width: 148, height: 210, margin: 12, footerY: 201 };
/** 80 mm thermal: 6 mm sides keep text inside the printable strip (see the doc). */
export const THERMAL = { width: 80, side: 6, content: 68 };

export const ROW = 5;
export const HEADER_ROW = 6;
export const SECTION_GAP = 6;
