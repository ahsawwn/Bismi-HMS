use crate::errors::AppError;

pub fn require_id(id: i64) -> Result<(), AppError> {
    if id > 0 {
        Ok(())
    } else {
        Err(AppError::Validation("id must be positive".into()))
    }
}

pub fn validate_code(code: &str) -> Result<(), AppError> {
    let bytes = code.as_bytes();
    let valid_char = |byte: &u8| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'_' || *byte == b'-'
    };
    if bytes.is_empty()
        || bytes.len() > 40
        || !valid_char(&bytes[0])
        || bytes.iter().any(|byte| !valid_char(byte))
    {
        return Err(AppError::Validation(
            "code must be 1-40 lowercase letters, digits, '_' or '-'".into(),
        ));
    }
    Ok(())
}

pub fn validate_label(label: &str) -> Result<(), AppError> {
    let trimmed = label.trim();
    if trimmed.is_empty() || trimmed.len() > 50 {
        Err(AppError::Validation("label must be 1-50 characters".into()))
    } else {
        Ok(())
    }
}

pub fn validate_sort_order(value: i64) -> Result<(), AppError> {
    if (0..=10_000).contains(&value) {
        Ok(())
    } else {
        Err(AppError::Validation(
            "sortOrder must be between 0 and 10000".into(),
        ))
    }
}
