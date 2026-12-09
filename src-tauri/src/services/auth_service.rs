use std::net::IpAddr;
use std::path::Path;

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rand_core::OsRng;

use crate::db::{self, repositories::user_repo};
use crate::errors::AppError;
use crate::models::session::LoginResponse;
use crate::models::user::{ChangePassword, CreateUser, LoginInput, SessionUser, SetupAdmin, User};
use crate::services::{audit_service, session_service};

pub fn has_users(db_path: &Path) -> Result<bool, AppError> {
    Ok(user_repo::count(&db::open(db_path)?)? > 0)
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Ok(Argon2::default()
        .hash_password(password.as_bytes(), &salt)?
        .to_string())
}

pub fn setup_admin(
    db_path: &Path,
    input: SetupAdmin,
    client_ip: IpAddr,
) -> Result<LoginResponse, AppError> {
    validate_username(&input.username)?;
    validate_full_name(&input.full_name)?;
    validate_password(&input.password)?;

    let connection = db::open(db_path)?;
    if user_repo::count(&connection)? > 0 {
        return Err(AppError::Domain {
            code: "SETUP_ALREADY_DONE",
            message: "The administrator account already exists".into(),
        });
    }
    let hash = hash_password(&input.password)?;
    let user = user_repo::create(
        &connection,
        &CreateUser {
            username: input.username,
            full_name: input.full_name,
            password: input.password,
            role_code: "admin".into(),
            staff_id: None,
            doctor_id: None,
        },
        &hash,
    )?;
    session_service::issue(db_path, &session_from(user), client_ip)
}

pub fn login(
    db_path: &Path,
    input: LoginInput,
    client_ip: IpAddr,
) -> Result<LoginResponse, AppError> {
    let username = input.username.trim();
    let connection = db::open(db_path)?;
    let Some(user) = user_repo::find_by_username(&connection, username)? else {
        return Err(invalid_credentials());
    };
    if !user.active {
        return Err(AppError::Domain {
            code: "ACCOUNT_INACTIVE",
            message: "This account is inactive. Ask an administrator to reactivate it.".into(),
        });
    }

    let parsed = PasswordHash::new(&user.password_hash).map_err(|_| invalid_credentials())?;
    if Argon2::default()
        .verify_password(input.password.as_bytes(), &parsed)
        .is_err()
    {
        return Err(invalid_credentials());
    }

    user_repo::touch_login(&connection, user.id)?;
    session_service::issue(db_path, &session_from(user), client_ip)
}

pub fn change_password(
    db_path: &Path,
    user_id: i64,
    input: ChangePassword,
) -> Result<(), AppError> {
    validate_password(&input.new_password)?;
    let connection = db::open(db_path)?;
    let user = user_repo::find_by_id(&connection, user_id)?
        .ok_or_else(|| AppError::NotFound(format!("user {user_id}")))?;
    let parsed = PasswordHash::new(&user.password_hash).map_err(|_| invalid_credentials())?;
    if Argon2::default()
        .verify_password(input.current_password.as_bytes(), &parsed)
        .is_err()
    {
        return Err(AppError::Domain {
            code: "INVALID_PASSWORD",
            message: "Current password is incorrect".into(),
        });
    }
    if Argon2::default()
        .verify_password(input.new_password.as_bytes(), &parsed)
        .is_ok()
    {
        return Err(AppError::Validation(
            "New password must be different from the current password".into(),
        ));
    }
    let hash = hash_password(&input.new_password)?;
    session_service::invalidate_user(db_path, user_id)?;
    user_repo::set_password(&connection, user_id, &hash, false)?;
    let summary = if user.must_change_password {
        "Password changed (required at first sign-in)"
    } else {
        "Password changed"
    };
    audit_service::record_in(
        &connection,
        "user.password_change",
        "user",
        Some(&user_id.to_string()),
        summary,
        Some(&user.username),
    )
}

pub fn must_change_password(db_path: &Path, user_id: i64) -> Result<bool, AppError> {
    let user = user_repo::find_by_id(&db::open(db_path)?, user_id)?
        .ok_or_else(|| AppError::NotFound(format!("user {user_id}")))?;
    Ok(user.must_change_password)
}

pub fn session_from(user: User) -> SessionUser {
    session_service::session_from(user)
}

fn invalid_credentials() -> AppError {
    AppError::Domain {
        code: "INVALID_CREDENTIALS",
        message: "Incorrect username or password".into(),
    }
}

pub fn validate_username(value: &str) -> Result<(), AppError> {
    let trimmed = value.trim();
    if trimmed.len() < 3 || trimmed.len() > 30 {
        return Err(AppError::Validation(
            "username must be 3-30 characters".into(),
        ));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(AppError::Validation(
            "username may contain only letters, numbers, dot, underscore and hyphen".into(),
        ));
    }
    Ok(())
}

pub fn validate_full_name(value: &str) -> Result<(), AppError> {
    let trimmed = value.trim();
    if trimmed.len() < 2 || trimmed.len() > 100 {
        return Err(AppError::Validation("name must be 2-100 characters".into()));
    }
    Ok(())
}

pub fn validate_password(value: &str) -> Result<(), AppError> {
    if value.len() < 8 || value.len() > 128 {
        return Err(AppError::Validation(
            "password must be 8-128 characters".into(),
        ));
    }
    let has_letter = value
        .chars()
        .any(|character| character.is_ascii_alphabetic());
    let has_digit = value.chars().any(|character| character.is_ascii_digit());
    if value.chars().any(char::is_whitespace) {
        return Err(AppError::Validation("password must not contain spaces".into()));
    }
    if !has_letter || !has_digit {
        return Err(AppError::Validation(
            "password must contain at least one letter and one digit".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-auth-test-{nanos}.db"))
    }

    #[test]
    fn setup_login_and_password_change() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        assert!(!has_users(&path).expect("has users"));

        let admin = setup_admin(
            &path,
            SetupAdmin {
                username: "admin".into(),
                full_name: "Clinic Admin".into(),
                password: "change-me-123".into(),
            },
            crate::services::lan_guard::loopback(),
        )
        .expect("setup");
        assert_eq!(admin.user.role, crate::models::user::Role::Admin);
        assert!(has_users(&path).expect("has users"));

        let session = login(
            &path,
            LoginInput {
                username: "ADMIN".into(),
                password: "change-me-123".into(),
            },
            crate::services::lan_guard::loopback(),
        )
        .expect("login");
        assert_eq!(session.user.id, admin.user.id);

        assert!(login(
            &path,
            LoginInput {
                username: "admin".into(),
                password: "wrong-password".into(),
            },
            crate::services::lan_guard::loopback(),
        )
        .is_err());

        change_password(
            &path,
            admin.user.id,
            ChangePassword {
                current_password: "change-me-123".into(),
                new_password: "a-better-password2".into(),
            },
        )
        .expect("change password");
        assert!(login(
            &path,
            LoginInput {
                username: "admin".into(),
                password: "a-better-password2".into(),
            },
            crate::services::lan_guard::loopback(),
        )
        .is_ok());
        assert!(validate_password("letters-only").is_err());
        std::fs::remove_file(path).ok();
    }
}
