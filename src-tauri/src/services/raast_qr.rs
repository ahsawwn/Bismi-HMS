//! Raast payment QR (EMVCo merchant-presented mode).
//!
//! TEST THIS QR WITH YOUR BANK BEFORE GOING LIVE. Different banks may require
//! tag 26 vs 27 or different sub-tag structure. Do not mark Raast paid without
//! seeing confirmation on the patient's phone.
//!
//! Nothing here talks to a bank: the QR only pre-fills the patient's banking
//! app, and reception records the payment by hand after seeing it succeed.

use std::path::Path;

use base64::Engine;
use qrcode::{Color, QrCode};
use rusqlite::Connection;

use crate::db::{self, repositories::settings_repo};
use crate::errors::AppError;
use crate::models::payment::{RaastQr, RaastQrInput};

/// Merchant account template. Change to "26" if the bank asks for it.
const MERCHANT_ACCOUNT_TAG: &str = "27";
const RAAST_ID: &str = "PK.COM.RAAST";
const NAME_MAX: usize = 25;
const CITY_MAX: usize = 15;
const REFERENCE_MAX: usize = 25;
/// Pixels per QR module, and the blank border scanners need around it.
const MODULE_PX: usize = 8;
const QUIET_MODULES: usize = 4;

#[derive(Debug, Clone, Default)]
pub struct RaastMerchant {
    pub id: String,
    pub name: String,
    pub city: String,
    pub mcc: String,
}

pub fn generate(db_path: &Path, input: RaastQrInput) -> Result<RaastQr, AppError> {
    let connection = db::open(db_path)?;
    let payload =
        generate_raast_payload(&merchant(&connection)?, input.amount_paise, &input.bill_reference)?;
    Ok(RaastQr {
        qr_data_url: generate_raast_qr(&payload)?,
        payload,
    })
}

pub fn merchant(connection: &Connection) -> Result<RaastMerchant, AppError> {
    let text = |key: &str| -> Result<String, AppError> {
        Ok(settings_repo::get(connection, key)?.unwrap_or_default())
    };
    Ok(RaastMerchant {
        id: text("raast.merchant_id")?,
        name: text("raast.merchant_name")?,
        city: text("raast.merchant_city")?,
        mcc: text("raast.mcc")?,
    })
}

/// Raast can only be switched on (or stay on) with a complete merchant. An
/// incomplete one still makes a QR for Settings → Test QR, never for patients.
pub fn assert_ready(connection: &Connection) -> Result<(), AppError> {
    let merchant = merchant(connection)?;
    let enabled = settings_repo::get(connection, "raast.enabled")?.as_deref() == Some("true");
    if enabled && (merchant.id.is_empty() || merchant.name.is_empty() || merchant.city.is_empty())
    {
        return Err(AppError::Domain {
            code: "RAAST_NOT_CONFIGURED",
            message: "Raast needs a merchant ID, name and city while it is enabled".into(),
        });
    }
    Ok(())
}

pub fn generate_raast_payload(
    merchant: &RaastMerchant,
    amount_paise: i64,
    bill_reference: &str,
) -> Result<String, AppError> {
    if amount_paise <= 0 {
        return Err(AppError::Validation(
            "amount must be greater than zero".into(),
        ));
    }
    // Sub-tag 01 (bank BIN) is left out: the bank derives it from the ID.
    let account = [
        field("00", RAAST_ID)?,
        optional("02", &ascii(&merchant.id, 99))?,
    ]
    .concat();
    let reference = optional("05", &ascii(bill_reference, REFERENCE_MAX))?;
    let payload = [
        field("00", "01")?,
        // Dynamic: the amount is part of the code.
        field("01", "12")?,
        field(MERCHANT_ACCOUNT_TAG, &account)?,
        field("52", &merchant.mcc)?,
        field("53", "586")?,
        field("54", &format!("{}.{:02}", amount_paise / 100, amount_paise % 100))?,
        field("58", "PK")?,
        optional("59", &ascii(&merchant.name, NAME_MAX))?,
        optional("60", &ascii(&merchant.city, CITY_MAX))?,
        optional("62", &reference)?,
        // The checksum covers its own tag and length.
        "6304".to_owned(),
    ]
    .concat();
    let crc = crc16_ccitt(payload.as_bytes());
    Ok(format!("{payload}{crc:04X}"))
}

/// `data:image/png;base64,…` for the payload.
pub fn generate_raast_qr(payload: &str) -> Result<String, AppError> {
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

/// Tag, two-digit length, value.
fn field(tag: &str, value: &str) -> Result<String, AppError> {
    if value.is_empty() || value.len() > 99 {
        return Err(AppError::Validation(format!(
            "Raast field {tag} must be 1-99 characters"
        )));
    }
    Ok(format!("{tag}{:02}{value}", value.len()))
}

/// EMVCo has no zero-length fields: an empty value drops the whole tag.
fn optional(tag: &str, value: &str) -> Result<String, AppError> {
    if value.is_empty() {
        return Ok(String::new());
    }
    field(tag, value)
}

/// Printable ASCII only, so the byte length always equals the character count.
fn ascii(value: &str, max: usize) -> String {
    let kept: String = value
        .trim()
        .chars()
        .filter(|character| character.is_ascii_graphic() || *character == ' ')
        .take(max)
        .collect();
    kept.trim_end().to_owned()
}

/// CRC16-CCITT (false): polynomial 0x1021, initial 0xFFFF, no final XOR.
fn crc16_ccitt(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0xFFFF, |crc, byte| {
        (0..8).fold(crc ^ (u16::from(*byte) << 8), |crc, _| {
            if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            }
        })
    })
}

#[cfg(test)]
mod tests;
