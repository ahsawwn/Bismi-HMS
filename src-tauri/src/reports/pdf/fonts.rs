//! Source Sans 3 bytes and exact advance widths, shared by the A4 builder and
//! the 80mm thermal PDFs so right-aligned amounts line up to the glyph.

use std::sync::OnceLock;

use ttf_parser::Face as TtfFace;

use super::style::{Face, PT_TO_MM};

const REGULAR: &[u8] = include_bytes!("../../../assets/fonts/SourceSans3-Regular.ttf");
const SEMIBOLD: &[u8] = include_bytes!("../../../assets/fonts/SourceSans3-Semibold.ttf");
const BOLD: &[u8] = include_bytes!("../../../assets/fonts/SourceSans3-Bold.ttf");
const ITALIC: &[u8] = include_bytes!("../../../assets/fonts/SourceSans3-It.ttf");

pub fn font_bytes(face: Face) -> &'static [u8] {
    match face {
        Face::Regular => REGULAR,
        Face::Semibold => SEMIBOLD,
        Face::Bold => BOLD,
        Face::Italic => ITALIC,
    }
}

fn parsed(face: Face) -> &'static TtfFace<'static> {
    static FACES: OnceLock<Vec<TtfFace<'static>>> = OnceLock::new();
    let faces = FACES.get_or_init(|| {
        Face::ALL
            .iter()
            .map(|face| TtfFace::parse(font_bytes(*face), 0).expect("bundled Source Sans 3"))
            .collect()
    });
    &faces[face.index()]
}

/// Advance of one character in em units; a missing glyph counts as a digit.
fn advance_em(face: &TtfFace<'static>, character: char) -> f32 {
    let units = face
        .glyph_index(character)
        .and_then(|glyph| face.glyph_hor_advance(glyph))
        .unwrap_or(500);
    f32::from(units) / f32::from(face.units_per_em())
}

/// Printed width in mm, including `tracking` points after every character.
pub fn text_width_mm(text: &str, face: Face, size: f32, tracking: f32) -> f32 {
    let font = parsed(face);
    text.chars()
        .map(|character| advance_em(font, character) * size + tracking)
        .sum::<f32>()
        * PT_TO_MM
}

/// Whether Source Sans 3 can draw this character (checked on the regular face).
pub fn has_glyph(character: char) -> bool {
    parsed(Face::Regular).glyph_index(character).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_are_tabular_in_every_weight() {
        for face in Face::ALL {
            let widths: Vec<f32> = ('0'..='9').map(|d| text_width_mm(&d.to_string(), face, 10.0, 0.0)).collect();
            assert!(widths.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.001), "{face:?} {widths:?}");
        }
    }

    #[test]
    fn wider_text_measures_wider() {
        assert!(text_width_mm("WWWW", Face::Regular, 9.5, 0.0) > text_width_mm("iiii", Face::Regular, 9.5, 0.0));
        assert!(text_width_mm("ABC", Face::Regular, 8.0, 0.3) > text_width_mm("ABC", Face::Regular, 8.0, 0.0));
    }
}
