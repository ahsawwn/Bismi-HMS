//! CNIC and phone spellings. Both are stored one way (12345-1234567-1,
//! 0300-1234567) whatever way they were typed, and compared by digits only.

use super::validate::max_length;
use crate::errors::AppError;

fn digits(value: &str) -> String {
    value.chars().filter(char::is_ascii_digit).collect()
}

/// The digits of a query made only of digits, dashes, spaces and +; a name
/// containing a number stays a name search.
pub(super) fn digits_query(query: &str) -> Option<String> {
    let number = query
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '-' | ' ' | '+'));
    Some(digits(query)).filter(|found| number && !found.is_empty())
}

/// 923001234567 / 00923001234567 / 3001234567 → 03001234567.
pub(super) fn local_phone(digits: &str) -> String {
    let national = digits
        .strip_prefix("0092")
        .or_else(|| digits.strip_prefix("92").filter(|rest| rest.len() == 10))
        .or_else(|| Some(digits).filter(|d| d.len() == 10 && d.starts_with('3')));
    match national {
        Some(rest) => format!("0{}", rest.trim_start_matches('0')),
        None => digits.to_owned(),
    }
}

/// Every digits-only spelling a stored phone may use for the same number.
pub(super) fn phone_keys(value: Option<&str>) -> Vec<String> {
    let local = local_phone(&digits(value.unwrap_or_default()));
    match local.strip_prefix('0') {
        _ if local.is_empty() => Vec::new(),
        Some(rest) if local.len() == 11 => {
            vec![local.clone(), format!("92{rest}"), format!("0092{rest}"), rest.to_owned()]
        }
        _ => vec![local],
    }
}

pub(super) fn cnic_key(value: Option<&str>) -> Option<String> {
    Some(digits(value.unwrap_or_default())).filter(|key| !key.is_empty())
}

/// Pakistani CNIC: 5 digits, 7 digits, 1 check digit (#####-#######-#).
pub(super) fn canonical_cnic(value: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(value) = value else { return Ok(None) };
    let key = digits(value);
    let plain = value.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | ' '));
    if !plain || key.len() != 13 || key.chars().all(|c| c == '0') {
        return Err(AppError::Validation(
            "CNIC must be 13 digits in the format #####-#######-#".into(),
        ));
    }
    Ok(Some(format!("{}-{}-{}", &key[..5], &key[5..12], &key[12..])))
}

pub(super) fn canonical_phone(value: Option<&str>, label: &str) -> Result<Option<String>, AppError> {
    let Some(value) = value else { return Ok(None) };
    if !value.chars().all(|c| c.is_ascii_digit() || matches!(c, '+' | ' ' | '-')) {
        return Err(AppError::Validation(format!(
            "{label} may contain only digits, spaces, dashes and +"
        )));
    }
    max_length(Some(value), 20, label)?;
    let local = local_phone(&digits(value));
    if local.len() == 11 && local.starts_with("03") {
        return Ok(Some(format!("{}-{}", &local[..4], &local[4..])));
    }
    Ok(Some(value.to_owned()))
}

/// Phones typed at the desk must be Pakistani mobiles (03XX-XXXXXXX).
pub(super) fn mobile(value: Option<&str>) -> Result<(), AppError> {
    let Some(value) = value else { return Ok(()) };
    let local = local_phone(&digits(value));
    if local.len() == 11 && local.starts_with("03") {
        return Ok(());
    }
    Err(AppError::Validation(
        "phone must be a Pakistani mobile like 0300-1234567".into(),
    ))
}
