//! The attendance station asks for a fresh code. Each device shows one code at
//! a time: issuing a new one leaves the previous code only a short grace.

use std::path::Path;

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use rand::rngs::OsRng;
use rand::{Rng, RngCore};
use rusqlite::Connection;

use crate::db::{self, repositories::qr_attendance_repo as repo, repositories::settings_repo};
use crate::errors::AppError;
use crate::models::qr_attendance::QrToken;
use crate::models::user::SessionUser;
use crate::services::{lan_guard, raast_qr};

use super::{domain, settings_in};

/// A scan already on its way when the station refreshes still lands.
const PREVIOUS_CODE_GRACE_SECONDS: i64 = 5;
const DEFAULT_PORT: &str = "3777";

/// 24 random bytes → 32 base64url characters.
fn random_token() -> String {
    let mut bytes = [0u8; 24];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn random_code(connection: &Connection) -> Result<String, AppError> {
    for _ in 0..20 {
        let code = format!("{:06}", OsRng.gen_range(0..1_000_000u32));
        if !repo::code_is_live(connection, &code)? {
            return Ok(code);
        }
    }
    Err(AppError::InvariantViolated("could not pick an unused attendance code".into()))
}

pub fn validate_device_id(device_id: &str) -> Result<String, AppError> {
    let device_id = device_id.trim().to_ascii_lowercase();
    let valid = (1..=40).contains(&device_id.len())
        && device_id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');
    if !valid {
        return Err(AppError::Validation(
            "Device name must be 1–40 letters, digits, '-' or '_' (for example reception_pc_1)".into(),
        ));
    }
    Ok(device_id)
}

/// `http://{lan ip}:{port}`, so a phone that never connected can find it.
fn server_url(db_path: &Path, connection: &Connection) -> Option<String> {
    let ip = lan_guard::lan_info(db_path).ok()?.effective_ip?;
    let port = settings_repo::get(connection, "server.port").ok().flatten();
    Some(format!("http://{ip}:{}", port.as_deref().unwrap_or(DEFAULT_PORT).trim()))
}

/// Stamps from SQLite are UTC `YYYY-MM-DD HH:MM:SS`; the payload uses ISO-8601.
fn iso(stamp: &str) -> String {
    format!("{}Z", stamp.replacen(' ', "T", 1))
}

pub fn issue_qr_token(db_path: &Path, actor: &SessionUser, device_id: &str) -> Result<QrToken, AppError> {
    let device_id = validate_device_id(device_id)?;
    let mut connection = db::open(db_path)?;
    let settings = settings_in(&connection)?;
    if !settings.enabled {
        return Err(domain("QR_DISABLED", "QR attendance is switched off in Settings → Attendance."));
    }
    let server = server_url(db_path, &connection);
    let transaction = connection.transaction()?;
    repo::purge_stale(&transaction)?;
    repo::cap_previous(&transaction, &device_id, PREVIOUS_CODE_GRACE_SECONDS)?;
    let token = random_token();
    let code = random_code(&transaction)?;
    let (id, created_at, expires_at) =
        repo::insert(&transaction, &token, &code, &device_id, actor.id, settings.ttl_seconds)?;
    transaction.commit()?;

    let json = serde_json::json!({
        "type": "bismi_attendance",
        "server": server,
        "token": token,
        "device_id": device_id,
        "issued_at": iso(&created_at),
    });
    let payload = STANDARD.encode(json.to_string());
    let qr_data_url = raast_qr::generate_raast_qr(&payload)?;
    Ok(QrToken {
        id,
        device_id,
        manual_code: code,
        created_at,
        expires_at,
        ttl_seconds: settings.ttl_seconds,
        refresh_seconds: settings.refresh_seconds,
        server,
        payload,
        qr_data_url,
    })
}
