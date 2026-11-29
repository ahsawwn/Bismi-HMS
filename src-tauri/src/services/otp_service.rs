//! Single-use 6-digit codes that reception/admin issue so a staff member can
//! close their shift or check out. Codes live 5 minutes, only the newest one
//! per user works, and 5 wrong guesses burn it.

use std::path::Path;

use rand::rngs::OsRng;
use rand::Rng;
use rusqlite::Connection;

use crate::db::{self, repositories::otp_repo, repositories::user_repo};
use crate::errors::AppError;
use crate::models::attendance::ShiftCloseOtp;
use crate::models::role::RoleProfile;
use crate::models::user::SessionUser;
use crate::services::audit_service;

pub const OTP_MINUTES: i64 = 5;

pub fn generate_code() -> String {
    format!("{:06}", OsRng.gen_range(0..1_000_000u32))
}

fn invalid() -> AppError {
    AppError::Domain {
        code: "OTP_INVALID",
        message: "That code is wrong, used or expired. Ask reception for a new one.".into(),
    }
}

pub fn required() -> AppError {
    AppError::Domain {
        code: "OTP_REQUIRED",
        message: "Enter the 6-digit code from reception to continue.".into(),
    }
}

/// Who may issue a code for `user_id`: admin for anyone (themselves
/// included); reception for anyone except themselves, so one receptionist can
/// release another at handover. Everyone else is refused.
pub fn ensure_may_issue(actor: &SessionUser, user_id: i64) -> Result<(), AppError> {
    match actor.role {
        RoleProfile::Admin => Ok(()),
        RoleProfile::Reception if actor.id != user_id => Ok(()),
        RoleProfile::Reception => Err(AppError::Domain {
            code: "OTP_SELF_ISSUE",
            message: "Another receptionist or an admin must issue your code.".into(),
        }),
        _ => Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Only reception or an admin can issue shift-close codes.".into(),
        }),
    }
}

/// Issues a fresh code for `user_id`, expiring any earlier live code. Self-issue
/// is refused for non-admins; it would make the second-person check meaningless.
pub fn create_shift_close_otp(
    db_path: &Path,
    actor: &SessionUser,
    user_id: i64,
) -> Result<ShiftCloseOtp, AppError> {
    ensure_may_issue(actor, user_id)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let user = user_repo::find_by_id(&transaction, user_id)?
        .filter(|user| user.active)
        .ok_or_else(|| AppError::NotFound(format!("active user {user_id}")))?;
    otp_repo::expire_live(&transaction, user_id)?;
    let code = generate_code();
    let (id, expires_at) = otp_repo::create(&transaction, user_id, &code, actor.id, OTP_MINUTES)?;
    // The code itself is never written to the audit log.
    audit_service::record_in(
        &transaction,
        "otp.create",
        "user",
        Some(&user_id.to_string()),
        &format!("Issued a shift-close code for {}", user.username),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    Ok(ShiftCloseOtp {
        id,
        user_id,
        code,
        expires_at,
    })
}

/// Consumes a code inside the caller's transaction so the OTP is only spent
/// if the guarded action (check-out, shift close) commits too.
pub fn consume_in(connection: &Connection, user_id: i64, code: &str) -> Result<i64, AppError> {
    let code = code.trim();
    if code.len() != 6 || !code.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid());
    }
    otp_repo::consume(connection, user_id, code)?.ok_or_else(invalid)
}

/// Call after the guarded transaction has finished (and rolled back on error):
/// a wrong code is counted on its own connection so the count survives.
pub fn after_attempt<T>(
    db_path: &Path,
    user_id: i64,
    result: Result<T, AppError>,
) -> Result<T, AppError> {
    if let Err(error) = &result {
        if error.code() == "OTP_INVALID" {
            otp_repo::record_failure(&db::open(db_path)?, user_id)?;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_six_digits() {
        for _ in 0..200 {
            let code = generate_code();
            assert_eq!(code.len(), 6);
            assert!(code.bytes().all(|byte| byte.is_ascii_digit()));
        }
    }
}
