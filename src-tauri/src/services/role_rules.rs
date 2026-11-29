use crate::errors::AppError;
use crate::models::role::{Capability, RoleProfile};

pub fn validate_code(value: &str) -> Result<String, AppError> {
    let code = value.trim();
    let bytes = code.as_bytes();
    let valid = |byte: &u8| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'_' || *byte == b'-'
    };
    if bytes.is_empty()
        || bytes.len() > 40
        || !bytes[0].is_ascii_lowercase()
        || bytes.iter().any(|byte| !valid(byte))
    {
        return Err(AppError::Validation(
            "code must be 1-40 lowercase letters, digits, '_' or '-', starting with a letter"
                .into(),
        ));
    }
    Ok(code.to_owned())
}

pub fn validate_label(value: &str) -> Result<String, AppError> {
    let label = value.trim();
    if label.is_empty() || label.len() > 50 {
        Err(AppError::Validation("label must be 1-50 characters".into()))
    } else {
        Ok(label.to_owned())
    }
}

pub fn validate_sort_order(value: i64) -> Result<i64, AppError> {
    if (0..=10_000).contains(&value) {
        Ok(value)
    } else {
        Err(AppError::Validation(
            "sortOrder must be between 0 and 10000".into(),
        ))
    }
}

/// Returns capabilities in canonical order after checking the profile ceiling.
/// Rejecting rather than filtering makes a client-side permission override fail
/// loudly instead of silently changing the role.
pub fn validate_permissions(
    profile: RoleProfile,
    permissions: &[Capability],
) -> Result<Vec<Capability>, AppError> {
    if permissions
        .iter()
        .any(|item| !Capability::allowed_for(profile, *item))
    {
        return Err(AppError::Domain {
            code: "ROLE_PERMISSION_NOT_ALLOWED",
            message: "That permission is not available to this role profile".into(),
        });
    }
    if !permissions.contains(&Capability::Authenticated) {
        return Err(AppError::Validation(
            "every role needs the authenticated permission".into(),
        ));
    }
    Ok(Capability::ALL
        .iter()
        .filter(|allowed| permissions.contains(allowed))
        .copied()
        .collect())
}
