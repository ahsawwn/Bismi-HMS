//! Small ESC/POS writer: dithered logo, crisp text, aligned compact rows.

/// POS-80 is an 80mm printer: 576 dots / 12-dot Font A = 48 columns.
/// Using 32 columns (the 58mm width) leaves a third of the paper blank.
pub const COLUMNS: usize = 48;
pub const ESC: u8 = 0x1b;
pub const GS: u8 = 0x1d;

/// Font A is 24 dots tall; four spare dots give a small readable gap.
const LINE_HEIGHT_DOTS: u8 = 24;
const LINE_GAP_DOTS: u8 = 4;

const LOGO: &[u8] = include_bytes!("logo_dithered.bin");
const LOGO_BYTES_PER_ROW: u8 = 8;
const LOGO_ROWS: u8 = 64;

pub struct EscPos {
    bytes: Vec<u8>,
}

impl EscPos {
    pub fn new() -> Self {
        let mut receipt = Self { bytes: Vec::new() };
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
            .saturating_add(LINE_GAP_DOTS);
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
        self.line(&clean(value, COLUMNS));
    }

    pub fn rule(&mut self, character: char) {
        self.line(&character.to_string().repeat(COLUMNS));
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
        let left_limit = COLUMNS.saturating_sub(right_len + 1);
        let left = clean(left, left_limit);
        let left_len = left.chars().count();
        let gap = COLUMNS.saturating_sub(left_len + right_len);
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
            if !line.is_empty() && candidate.chars().count() > COLUMNS {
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

    pub fn logo(&mut self) {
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
mod tests {
    use super::*;

    #[test]
    fn rows_keep_the_right_value_and_never_exceed_48_columns() {
        // Skip init commands so the assertion measures the row alone.
        let mut receipt = EscPos { bytes: Vec::new() };
        receipt.row(
            "A very long patient name that should be shortened",
            "Rs 12,345.00",
        );
        let bytes = receipt.finish();
        let text = String::from_utf8_lossy(&bytes);
        let line = text.lines().next().unwrap();
        assert_eq!(line.chars().count(), COLUMNS);
        assert!(line.ends_with("Rs 12,345.00"));
    }

    #[test]
    fn raster_logo_uses_a_complete_64_row_bitmap() {
        let mut receipt = EscPos::new();
        receipt.logo();
        assert!(receipt
            .bytes
            .windows(8)
            .any(|w| w == [GS, b'v', b'0', 0, 8, 0, 64, 0]));
        assert_eq!(
            LOGO.len(),
            usize::from(LOGO_BYTES_PER_ROW) * usize::from(LOGO_ROWS)
        );
    }
}
