//! The WhatsApp referral text and its `wa.me` link. URL scheme only: nothing is
//! sent from here; the user taps Send in WhatsApp.

use chrono::{Local, NaiveDateTime, TimeZone, Utc};
use rusqlite::Connection;

use crate::db::repositories::{referral_repo::ShareData, settings_repo};
use crate::errors::AppError;
use crate::models::referral::{ReferralShare, WhatsappSettings};
use crate::reports::pdf::format_pkr;

pub fn settings(conn: &Connection) -> Result<WhatsappSettings, AppError> {
    let get = |key: &str| -> Result<String, AppError> { Ok(settings_repo::get(conn, key)?.unwrap_or_default()) };
    let name = get("whatsapp.idc_name")?;
    Ok(WhatsappSettings {
        enabled: get("whatsapp.enabled")? != "false",
        idc_number: get("whatsapp.idc_number")?,
        idc_name: if name.trim().is_empty() { "IDC Representative".into() } else { name },
    })
}

/// `Rs. 3,500` (paise only when there are some).
fn rupees(paise: i64) -> String {
    format_pkr(paise).replacen("Rs ", "Rs. ", 1).trim_end_matches(".00").to_owned()
}

/// UTC stamp → host local `YYYY-MM-DD HH:MM`.
fn local_minute(utc: &str) -> String {
    NaiveDateTime::parse_from_str(utc, "%Y-%m-%d %H:%M:%S")
        .map(|naive| Utc.from_utc_datetime(&naive).with_timezone(&Local).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|_| utc.chars().take(16).collect())
}

pub fn text(data: &ShareData) -> String {
    let dash = |value: &Option<String>| value.clone().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| "-".into());
    format!(
        "New test referral — Bismi Complex Hospital\n\n\
         Patient: {}\nCNIC: {}\nPhone: {}\nTests: {}\nAmount: {}\nReferred by: {}\nDate: {}\nSample: {}",
        data.patient_name,
        dash(&data.cnic),
        dash(&data.phone),
        data.tests.join(", "),
        rupees(data.amount_paise),
        data.doctor_name.clone().unwrap_or_else(|| "Walk-in".into()),
        local_minute(&data.ordered_at),
        if data.sample_collected { "already collected" } else { "to be collected" },
    )
}

/// RFC 3986 unreserved characters stay; everything else is %XX (UTF-8 bytes).
pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Digits only; a leading 0 (local 03…) becomes Pakistan's 92.
pub fn normalize_number(raw: &str) -> String {
    let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
    match digits.strip_prefix("00") {
        Some(rest) => rest.to_owned(),
        None => match digits.strip_prefix('0') {
            Some(rest) => format!("92{rest}"),
            None => digits,
        },
    }
}

pub fn share(settings: &WhatsappSettings, message: String) -> ReferralShare {
    let number = normalize_number(&settings.idc_number);
    let reason = if !settings.enabled {
        Some("WhatsApp sharing is off — Settings → Notifications".to_owned())
    } else if number.len() < 10 {
        Some("Configure IDC number in Settings → Notifications".to_owned())
    } else {
        None
    };
    ReferralShare {
        enabled: reason.is_none(),
        url: reason.is_none().then(|| format!("https://wa.me/{number}?text={}", encode(&message))),
        reason,
        idc_name: settings.idc_name.clone(),
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_text_and_numbers() {
        assert_eq!(encode("Rs. 3,500\nA&B"), "Rs.%203%2C500%0AA%26B");
        assert_eq!(encode("—"), "%E2%80%94");
        assert_eq!(normalize_number("0300-1234567"), "923001234567");
        assert_eq!(normalize_number("+92 300 1234567"), "923001234567");
        assert_eq!(rupees(350_000), "Rs. 3,500");
        assert_eq!(rupees(350_050), "Rs. 3,500.50");
    }

    #[test]
    fn share_is_disabled_without_a_number() {
        let off = WhatsappSettings { enabled: true, idc_number: String::new(), idc_name: "IDC".into() };
        let share = share(&off, "hi".into());
        assert!(!share.enabled && share.url.is_none());
        assert!(share.reason.unwrap().contains("Configure IDC number"));
    }
}
