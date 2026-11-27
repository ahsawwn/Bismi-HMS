use std::path::Path;

use crate::db::{self, repositories::user_repo};
use crate::errors::AppError;
use crate::models::user::{CreateUser, Role, UpdateUser, User};
use crate::services::auth_service::{
    hash_password, validate_full_name, validate_password, validate_username,
};
use crate::services::session_service;

pub fn list(db_path: &Path) -> Result<Vec<User>, AppError> {
    user_repo::list(&db::open(db_path)?)
}

pub fn create(db_path: &Path, actor_id: i64, input: CreateUser) -> Result<User, AppError> {
    require_id(actor_id)?;
    validate_username(&input.username)?;
    validate_full_name(&input.full_name)?;
    validate_password(&input.password)?;
    let connection = db::open(db_path)?;
    if user_repo::find_by_username(&connection, &input.username)?.is_some() {
        return Err(AppError::Domain {
            code: "USERNAME_TAKEN",
            message: "That username is already in use".into(),
        });
    }
    let hash = hash_password(&input.password)?;
    user_repo::create(&connection, &input, &hash)
}

pub fn update(db_path: &Path, actor_id: i64, id: i64, input: UpdateUser) -> Result<User, AppError> {
    require_id(actor_id)?;
    require_id(id)?;
    validate_full_name(&input.full_name)?;
    let connection = db::open(db_path)?;
    if id == actor_id && (input.role != Role::Admin || !input.active) {
        return Err(AppError::Domain {
            code: "CANNOT_MODIFY_SELF",
            message: "You cannot demote or deactivate your own account".into(),
        });
    }
    ensure_admin_remains(&connection, id, input.role, input.active)?;
    let updated = user_repo::update(&connection, id, &input)?;
    session_service::invalidate_user(db_path, id)?;
    Ok(updated)
}

pub fn deactivate(db_path: &Path, actor_id: i64, id: i64) -> Result<User, AppError> {
    require_id(actor_id)?;
    require_id(id)?;
    if id == actor_id {
        return Err(AppError::Domain {
            code: "CANNOT_MODIFY_SELF",
            message: "You cannot deactivate your own account".into(),
        });
    }
    let connection = db::open(db_path)?;
    ensure_admin_remains(&connection, id, Role::Accountant, false)?;
    let user = user_repo::find_by_id(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("user {id}")))?;
    let updated = user_repo::update(
        &connection,
        id,
        &UpdateUser {
            full_name: user.full_name,
            role: user.role,
            active: false,
            staff_id: user.staff_id,
            doctor_id: user.doctor_id,
        },
    )?;
    session_service::invalidate_user(db_path, id)?;
    Ok(updated)
}

pub fn reset_password(
    db_path: &Path,
    actor_id: i64,
    id: i64,
    password: String,
) -> Result<(), AppError> {
    require_id(actor_id)?;
    require_id(id)?;
    validate_password(&password)?;
    let connection = db::open(db_path)?;
    if user_repo::find_by_id(&connection, id)?.is_none() {
        return Err(AppError::NotFound(format!("user {id}")));
    }
    let hash = hash_password(&password)?;
    session_service::invalidate_user(db_path, id)?;
    user_repo::set_password(&connection, id, &hash, false)
}

fn ensure_admin_remains(
    connection: &rusqlite::Connection,
    id: i64,
    next_role: Role,
    next_active: bool,
) -> Result<(), AppError> {
    if next_role == Role::Admin && next_active {
        return Ok(());
    }
    let remaining: i64 = connection.query_row(
        "SELECT COUNT(*) FROM users WHERE role = 'admin' AND active = 1 AND id != ?1",
        rusqlite::params![id],
        |row| row.get(0),
    )?;
    if remaining == 0 {
        return Err(AppError::Domain {
            code: "LAST_ADMIN",
            message: "At least one active administrator is required".into(),
        });
    }
    Ok(())
}

fn require_id(id: i64) -> Result<(), AppError> {
    if id <= 0 {
        Err(AppError::Validation("id must be positive".into()))
    } else {
        Ok(())
    }
}
