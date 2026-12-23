//! Small ESC/POS writer: dithered logo, crisp text, aligned compact rows.

use super::escpos_text::{clean, columns_row, wrap};
use super::thermal_style::ThermalStyle;

pub const ESC: u8 = 0x1b;
pub const GS: u8 = 0x1d;

/// Font A is 24 dots tall; the saved gap adds breathing room between rows.
const LINE_HEIGHT_DOTS: u8 = 24;

/// At least 24 mm of blank paper: the print head sits 12-15 mm before the
/// tear bar, and the rest is the margin under the last line.
const END_FEED_LINES: usize = 8;

const LOGO: &[u8] = include_bytes!("logo_dithered.bin");
const LOGO_BYTES_PER_ROW: u8 = 8;
const LOGO_ROWS: u8 = 64;

pub struct EscPos {
    bytes: Vec<u8>,
    style: ThermalStyle,
}

impl EscPos {
    pub fn styled(style: ThermalStyle) -> Self {
        let mut receipt = Self {
            bytes: Vec::new(),
            style,
        };
        receipt.command(&[ESC, b'@']);
        receipt.command(&[ESC, b't', 0]);
        receipt.line_spacing(1);
        receipt
    }

    fn command(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    fn line_spacing(&mut self, height: u8) {
        let dots = LINE_HEIGHT_DOTS
            .saturating_mul(height)
            .saturating_add(self.style.line_gap_dots);
        self.command(&[ESC, b'3', dots]);
    }

    pub fn align(&mut self, value: u8) {
        self.command(&[ESC, b'a', value]);
    }

    pub fn bold(&mut self, on: bool) {
        self.command(&[ESC, b'E', u8::from(on)]);
    }

    /// Enlarged glyphs need proportionally larger line spacing to avoid a
    /// double-height line colliding with the row beneath it.
    pub fn size(&mut self, width: u8, height: u8) {
        self.command(&[GS, b'!', ((width - 1) << 4) | (height - 1)]);
        self.line_spacing(height);
    }

    /// One line, or several when the text is wider than the paper: the printer
    /// would otherwise break it in the middle of a word.
    pub fn line(&mut self, value: &str) {
        let value = clean(value);
        if value.len() <= self.style.columns {
            self.raw_line(&value);
        } else {
            self.paragraph(&value);
        }
    }

    fn raw_line(&mut self, value: &str) {
        self.command(value.as_bytes());
        self.command(b"\n");
    }

    pub fn rule(&mut self, character: char) {
        self.line(&character.to_string().repeat(self.style.columns));
    }

    pub fn section(&mut self, title: &str) {
        self.bold(true);
        self.line(title);
        self.bold(false);
    }

    /// Label and right-aligned value; long text wraps, nothing is cut.
    pub fn row(&mut self, left: &str, right: &str) {
        for line in columns_row(&clean(left), clean(right).trim(), self.style.columns) {
            self.raw_line(&line);
        }
    }

    /// Word-wrapped text; leading spaces become a hanging indent.
    pub fn paragraph(&mut self, value: &str) {
        for line in wrap(&clean(value), self.style.columns) {
            self.raw_line(&line);
        }
    }

    /// The raster logo is embedded, but staff can hide it from Settings.
    pub fn logo(&mut self) {
        if !self.style.logo_enabled {
            return;
        }
        self.align(1);
        self.command(&[GS, b'v', b'0', 0, LOGO_BYTES_PER_ROW, 0, LOGO_ROWS, 0]);
        self.bytes.extend_from_slice(LOGO);
    }

    /// Feeds the last line past the tear bar or cutter, then makes a partial
    /// cut there (`GS V 1`). The feed is plain line feeds because a printer
    /// without a cutter ignores `GS V 66` whole, its feed included.
    pub fn finish(mut self) -> Vec<u8> {
        self.command(&[b'\n'; END_FEED_LINES]);
        self.command(&[GS, b'V', 1]);
        self.bytes
    }
}

#[cfg(test)]
#[path = "escpos_writer_tests.rs"]
mod tests;
