//! Small ESC/POS writer: dithered logo, crisp text, aligned compact rows.

use super::thermal_style::ThermalStyle;

pub const ESC: u8 = 0x1b;
pub const GS: u8 = 0x1d;

/// Font A is 24 dots tall; the saved gap adds breathing room between rows.
const LINE_HEIGHT_DOTS: u8 = 24;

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

    pub fn text(&mut self, value: &str) {
        self.bytes
            .extend_from_slice(clean(value, usize::MAX).as_bytes());
    }

    pub fn line(&mut self, value: &str) {
        self.text(value);
        self.command(b"\n");
    }

    /// Centred header/footer text must not wrap onto a second row.
    pub fn fitted_line(&mut self, value: &str) {
        self.line(&clean(value, self.style.columns));
    }

    pub fn rule(&mut self, character: char) {
        self.line(&character.to_string().repeat(self.style.columns));
    }

    pub fn section(&mut self, title: &str) {
        self.bold(true);
        self.line(title);
        self.bold(false);
    }

    /// Right value is preserved; the left label is shortened if needed. This
    /// prevents date and amount columns from wrapping or crossing each other.
    pub fn row(&mut self, left: &str, right: &str) {
        let right = clean(right, 16);
        let right_len = right.chars().count();
        let left_limit = self.style.columns.saturating_sub(right_len + 1);
        let left = clean(left, left_limit);
        let left_len = left.chars().count();
        let gap = self.style.columns.saturating_sub(left_len + right_len);
        self.line(&format!("{left}{}{right}", " ".repeat(gap)));
    }

    pub fn paragraph(&mut self, value: &str) {
        let mut line = String::new();
        for word in clean(value, usize::MAX).split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && candidate.chars().count() > self.style.columns {
                self.line(&line);
                line = word.to_owned();
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            self.line(&line);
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

    pub fn finish(mut self) -> Vec<u8> {
        self.command(b"\n\n\n");
        self.bytes
    }
}

fn clean(value: &str, limit: usize) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_graphic() || character == ' ' {
                character
            } else {
                '?'
            }
        })
        .take(limit)
        .collect()
}

#[cfg(test)]
#[path = "escpos_writer_tests.rs"]
mod tests;
