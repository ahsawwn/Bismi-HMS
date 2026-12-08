//! QR attendance. The reception PC (attendance station) shows a one-time token
//! as a QR code plus a 6-digit manual code; it lives `token_ttl_seconds` (60)
//! and the station refreshes it every `refresh_interval_seconds` (45) and at
//! once after it is spent. A phone scan or the typed code proves presence for
//! check-in, check-out, pause, resume and shift close.
//!
//! Spending is one UPDATE whose WHERE carries `used_at IS NULL AND
//! expires_at > now` (`qr_attendance_repo::consume`) — never SELECT then
//! UPDATE. One token is one use, whoever scans it.

use std::net::IpAddr;
use std::path::Path;

use rusqlite::Connection;

use crate::db::repositories::qr_attendance_repo::{self as repo, SpentToken, TokenProblem};
use crate::db::{self, repositories::settings_repo};
use crate::errors::AppError;
use crate::models::qr_attendance::{AttendanceAction, QrSettings};
use crate::models::user::SessionUser;
use crate::services::events::{AppEvent, EventBus};
use crate::services::lan_guard;

mod issue;
mod overrides;
mod perform;
mod scan;

pub use issue::issue_qr_token;
pub use overrides::{cancel_override, decide_override, list_overrides, request_override};
pub use scan::{attendance_state, scan};

#[cfg(test)]
mod tests;

/// Wrong manual codes allowed per user in 10 minutes before entry locks.
const MAX_CODE_FAILURES: i64 = 5;

fn domain(code: &'static str, message: &str) -> AppError {
    AppError::Domain { code, message: message.into() }
}

pub fn settings_in(connection: &Connection) -> Result<QrSettings, AppError> {
    let flag = |key: &str, default: bool| -> Result<bool, AppError> {
        Ok(settings_repo::get(connection, key)?
            .map(|value| matches!(value.trim(), "true" | "1" | "yes"))
            .unwrap_or(default))
    };
    let number = |key: &str, default: i64, min: i64, max: i64| -> Result<i64, AppError> {
        Ok(settings_repo::get(connection, key)?
            .and_then(|value| value.trim().parse::<i64>().ok())
            .unwrap_or(default)
            .clamp(min, max))
    };
    let ttl_seconds = number("qr_attendance.token_ttl_seconds", 60, 15, 300)?;
    let refresh = number("qr_attendance.refresh_interval_seconds", 45, 10, 300)?;
    Ok(QrSettings {
        enabled: flag("qr_attendance.enabled", true)?,
        ttl_seconds,
        // The station must refresh before its code dies.
        refresh_seconds: refresh.min(ttl_seconds - 5),
        require_lan: flag("qr_attendance.require_lan", true)?,
        otp_fallback: flag("qr_attendance.otp_fallback", false)?,
    })
}

pub fn settings(db_path: &Path) -> Result<QrSettings, AppError> {
    settings_in(&db::open(db_path)?)
}

pub fn required() -> AppError {
    domain("QR_REQUIRED", "Scan the QR code on the reception screen, or type the 6-digit code shown under it.")
}

/// OTPs work while QR is off, or with the "Manual OTP fallback" setting on.
pub fn ensure_otp_allowed(settings: &QrSettings) -> Result<(), AppError> {
    if settings.enabled && !settings.otp_fallback {
        return Err(domain(
            "OTP_DISABLED",
            "Codes from reception are switched off. Scan the QR code on the reception screen instead.",
        ));
    }
    Ok(())
}

fn is_manual_code(proof: &str) -> bool {
    proof.len() == 6 && proof.bytes().all(|byte| byte.is_ascii_digit())
}

/// `attendance_events.method` for a proof: typed code or scanned token.
pub fn method_of(proof: &str) -> &'static str {
    if is_manual_code(proof.trim()) { "qr_code" } else { "qr_scan" }
}

/// Phones must be on the hospital LAN; the station host itself always is.
pub fn ensure_on_lan(settings: &QrSettings, client_ip: IpAddr) -> Result<(), AppError> {
    if !settings.require_lan || client_ip.is_loopback() || lan_guard::is_on_same_lan(client_ip) {
        return Ok(());
    }
    Err(domain("NOT_ON_HOSPITAL_NETWORK", "Not on hospital network. Connect to the hospital Wi-Fi and scan again."))
}

fn problem_error(problem: TokenProblem) -> AppError {
    match problem {
        TokenProblem::Used => domain("QR_ALREADY_USED", "This QR was already used. Scan the new code on screen."),
        TokenProblem::Expired => domain("QR_EXPIRED", "QR expired. Refresh and try again."),
        TokenProblem::Unknown => domain("QR_INVALID", "That code is not from this hospital's attendance screen."),
    }
}

/// Read-only check before asking which action to take.
pub fn ensure_live(connection: &Connection, proof: &str) -> Result<(), AppError> {
    let proof = proof.trim();
    match repo::problem_with(connection, proof, is_manual_code(proof))? {
        None => Ok(()),
        Some(problem) => Err(problem_error(problem)),
    }
}

/// Manual codes are only 6 digits: 5 wrong ones in 10 minutes lock entry.
pub(crate) fn ensure_not_locked(connection: &Connection, user_id: i64, proof: &str) -> Result<(), AppError> {
    if is_manual_code(proof.trim()) && repo::recent_code_failures(connection, user_id)? >= MAX_CODE_FAILURES {
        return Err(domain("QR_CODE_LOCKED", "Too many wrong codes. Scan the QR instead, or wait 10 minutes."));
    }
    Ok(())
}

/// Spends the token inside the caller's transaction, so it is only used up if
/// the guarded action commits too.
pub fn consume_in(
    connection: &Connection,
    actor: &SessionUser,
    proof: &str,
    action: AttendanceAction,
    client_ip: IpAddr,
) -> Result<SpentToken, AppError> {
    let proof = proof.trim();
    if proof.is_empty() {
        return Err(required());
    }
    let by_code = is_manual_code(proof);
    ensure_not_locked(connection, actor.id, proof)?;
    if let Some(token) = repo::consume(connection, proof, by_code, actor.id, action.as_str(), &client_ip.to_string())? {
        return Ok(token);
    }
    let problem = repo::problem_with(connection, proof, by_code)?.unwrap_or(TokenProblem::Used);
    Err(problem_error(problem))
}

/// After the guarded transaction rolled back: a wrong manual code is counted
/// on its own connection so the count survives.
pub fn after_attempt<T>(db_path: &Path, user_id: i64, result: Result<T, AppError>) -> Result<T, AppError> {
    if let Err(error) = &result {
        if error.code() == "QR_INVALID" {
            repo::record_code_failure(&db::open(db_path)?, user_id)?;
        }
    }
    result
}

/// Tells the issuing station its code is gone, so it shows a fresh one now.
pub fn announce_spent(events: &EventBus, token: &SpentToken) {
    if let Some(issuer) = token.issued_by {
        events.publish(AppEvent::AttendanceQrUsed {
            user_id: issuer,
            device_id: token.device_id.clone(),
            token_id: token.id,
        });
    }
}
