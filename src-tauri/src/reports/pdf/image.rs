//! Embedded photos (ultrasound images). JPEG goes in as-is (DCT); PNG is
//! decoded to 8-bit RGB with any transparency flattened onto white.

use std::io::Cursor;

use printpdf::{ColorBits, ColorSpace, Image, ImageFilter, ImageTransform, ImageXObject, Mm, Px};

use super::PdfReport;

/// Width, height and component count from a JPEG's SOF marker.
fn jpeg_info(bytes: &[u8]) -> Option<(usize, usize, u8)> {
    let mut i = 2;
    while i + 9 < bytes.len() {
        if bytes[i] != 0xFF {
            i += 1;
            continue;
        }
        let marker = bytes[i + 1];
        if marker == 0xFF {
            i += 1;
            continue;
        }
        let length = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
        let is_sof = (0xC0..=0xCF).contains(&marker) && ![0xC4, 0xC8, 0xCC].contains(&marker);
        if is_sof {
            let height = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as usize;
            let width = u16::from_be_bytes([bytes[i + 7], bytes[i + 8]]) as usize;
            return Some((width, height, bytes[i + 9]));
        }
        i += 2 + length;
    }
    None
}

fn jpeg_xobject(bytes: &[u8]) -> Option<ImageXObject> {
    let (width, height, components) = jpeg_info(bytes)?;
    let color_space = match components {
        1 => ColorSpace::Greyscale,
        4 => ColorSpace::Cmyk,
        _ => ColorSpace::Rgb,
    };
    Some(ImageXObject {
        width: Px(width),
        height: Px(height),
        color_space,
        bits_per_component: ColorBits::Bit8,
        interpolate: true,
        image_data: bytes.to_vec(),
        image_filter: Some(ImageFilter::DCT),
        smask: None,
        clipping_bbox: None,
    })
}

fn png_xobject(bytes: &[u8]) -> Option<ImageXObject> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buffer).ok()?;
    let pixels = (info.width * info.height) as usize;
    let data = &buffer[..info.line_size * info.height as usize];
    let blend = |value: u8, alpha: u8| ((value as u16 * alpha as u16 + 255 * (255 - alpha as u16)) / 255) as u8;
    let rgb: Vec<u8> = match info.color_type {
        png::ColorType::Rgb => data.to_vec(),
        png::ColorType::Rgba => data.as_chunks::<4>().0.iter().flat_map(|p| [blend(p[0], p[3]), blend(p[1], p[3]), blend(p[2], p[3])]).collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g]).collect(),
        png::ColorType::GrayscaleAlpha => data.as_chunks::<2>().0.iter().flat_map(|p| { let g = blend(p[0], p[1]); [g, g, g] }).collect(),
        png::ColorType::Indexed => return None,
    };
    if rgb.len() != pixels * 3 {
        return None;
    }
    Some(ImageXObject {
        width: Px(info.width as usize),
        height: Px(info.height as usize),
        color_space: ColorSpace::Rgb,
        bits_per_component: ColorBits::Bit8,
        interpolate: true,
        image_data: rgb,
        image_filter: None,
        smask: None,
        clipping_bbox: None,
    })
}

impl PdfReport {
    /// Up to `images.len()` pictures side by side, each fitted into a cell of the
    /// content width and `max_height` mm. Unreadable images are skipped; returns
    /// how many were drawn.
    pub fn image_row(&mut self, images: &[Vec<u8>], max_height: f32) -> usize {
        let objects: Vec<ImageXObject> = images
            .iter()
            .filter_map(|bytes| if bytes.starts_with(&[0xFF, 0xD8]) { jpeg_xobject(bytes) } else { png_xobject(bytes) })
            .collect();
        if objects.is_empty() {
            return 0;
        }
        let gap = 4.0;
        let cell = (self.content_width - gap * (objects.len() as f32 - 1.0)) / objects.len() as f32;
        self.ensure_space(max_height + 4.0);
        let top = self.y.0;
        let count = objects.len();
        for (index, object) in objects.into_iter().enumerate() {
            let (w, h) = (object.width.0 as f32, object.height.0 as f32);
            // Size at 300 dpi, then scale so the picture fits its cell.
            let natural_w = w / 300.0 * 25.4;
            let natural_h = h / 300.0 * 25.4;
            let scale = (cell / natural_w).min(max_height / natural_h);
            let x = self.margin + index as f32 * (cell + gap);
            Image::from(object).add_to_layer(self.layer(), ImageTransform {
                translate_x: Some(Mm(x)),
                translate_y: Some(Mm(top - natural_h * scale)),
                scale_x: Some(scale),
                scale_y: Some(scale),
                dpi: Some(300.0),
                ..Default::default()
            });
        }
        self.y.0 = top - max_height - 4.0;
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_jpeg_size_from_sof() {
        // SOI, APP0 (len 4), SOF0 (len 11): 8-bit, 20 high, 30 wide, 3 components.
        let bytes = [0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00,
            0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x14, 0x00, 0x1E, 0x03, 0, 0, 0, 0];
        assert_eq!(jpeg_info(&bytes), Some((30, 20, 3)));
    }
}
