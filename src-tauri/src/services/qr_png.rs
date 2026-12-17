//! Shared QR-code-to-PNG-data-URI encoder, lifted out of `raast_qr.rs` so
//! other document kinds (anti-forgery verification QRs) can reuse the same
//! pixel-matrix-to-PNG logic without depending on anything Raast-specific.

use base64::Engine;
use qrcode::{Color, QrCode};

use crate::errors::AppError;

/// Pixels per QR module, and the blank border scanners need around it.
pub const MODULE_PX: usize = 8;
pub const QUIET_MODULES: usize = 4;

/// `data:image/png;base64,…` for the payload.
pub fn to_data_uri(payload: &str) -> Result<String, AppError> {
    let code = QrCode::new(payload)
        .map_err(|error| AppError::Validation(format!("the QR payload is too long: {error}")))?;
    let modules = code.width();
    let colors = code.to_colors();
    let side = (modules + 2 * QUIET_MODULES) * MODULE_PX;
    let mut pixels = vec![255u8; side * side];
    for (index, color) in colors.iter().enumerate() {
        if *color == Color::Dark {
            let left = (index % modules + QUIET_MODULES) * MODULE_PX;
            let top = (index / modules + QUIET_MODULES) * MODULE_PX;
            for y in top..top + MODULE_PX {
                pixels[y * side + left..y * side + left + MODULE_PX].fill(0);
            }
        }
    }
    let png = encode_png(&pixels, side as u32)
        .map_err(|error| AppError::InvariantViolated(format!("QR image: {error}")))?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(png);
    Ok(format!("data:image/png;base64,{encoded}"))
}

fn encode_png(pixels: &[u8], side: u32) -> Result<Vec<u8>, png::EncodingError> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, side, side);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels)?;
    writer.finish()?;
    Ok(bytes)
}
