mod audit;

use std::path::Path;

use crate::db::{
    self,
    repositories::{doctor_repo, staff_repo, user_repo},
};
use crate::errors::AppError;
use crate::models::user::{CreateUser, Role, UpdateUser, User};
use crate::services::auth_service::{
    hash_password, validate_full_name, validate_password, validate_username,
};
use crate::services::{role_service, session_service};

pub fn list(db_path: &Path) -> Result<Vec<User>, AppError> {
    user_repo::list(&db::open(db_path)?)
}

pub fn create(db_path: &Path, actor_id: i64, mut input: CreateUser) -> Result<User, AppError> {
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
    let role = role_service::ensure_active(&connection, &input.role_code)?;
    input.role_code = role.code;
    input.doctor_id = normalize_doctor_link(&connection, role.profile, input.doctor_id, 0)?;
    ensure_nurse_ward(&connection, role.profile, input.staff_id)?;
    let hash = hash_password(&input.password)?;
    let user = user_repo::create(&connection, &input, &hash)?;
    audit::record(&connection, actor_id, "user.create", &user, "Created")?;
    Ok(user)
}

pub fn update(
    db_path: &Path,
    actor_id: i64,
    id: i64,
    mut input: UpdateUser,
) -> Result<User, AppError> {
    require_id(actor_id)?;
    require_id(id)?;
    validate_full_name(&input.full_name)?;
    let connection = db::open(db_path)?;
    let role = role_service::ensure_active(&connection, &input.role_code)?;
    input.role_code = role.code;
    if id == actor_id && (role.profile != Role::Admin || !input.active) {
        return Err(AppError::Domain {
            code: "CANNOT_MODIFY_SELF",
            message: "You cannot demote or deactivate your own account".into(),
        });
    }
    ensure_admin_remains(&connection, id, role.profile, input.active)?;
    if input.active {
        input.doctor_id = normalize_doctor_link(&connection, role.profile, input.doctor_id, id)?;
        ensure_nurse_ward(&connection, role.profile, input.staff_id)?;
    } else if role.profile != Role::Doctor {
        input.doctor_id = None;
    }
    let updated = user_repo::update(&connection, id, &input)?;
    session_service::invalidate_user(db_path, id)?;
    audit::record(&connection, actor_id, "user.update", &updated, "Updated")?;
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
            role_code: user.role_code,
            active: false,
            staff_id: user.staff_id,
            doctor_id: user.doctor_id,
        },
    )?;
    session_service::invalidate_user(db_path, id)?;
    audit::record(&connection, actor_id, "user.deactivate", &updated, "Deactivated")?;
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
    let user = user_repo::find_by_id(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("user {id}")))?;
    let hash = hash_password(&password)?;
    session_service::invalidate_user(db_path, id)?;
    user_repo::set_password(&connection, id, &hash, false)?;
    audit::record(&connection, actor_id, "user.password_reset", &user, "Reset the password of")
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
        "SELECT COUNT(*) FROM users u JOIN roles r ON r.code = u.role \
         WHERE r.profile = 'admin' AND u.active = 1 AND u.id != ?1",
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

/// Doctor accounts must point at one active doctor that no other active account uses.
/// Every other role is stored without a doctor link.
fn normalize_doctor_link(
    connection: &rusqlite::Connection,
    role: Role,
    doctor_id: Option<i64>,
    exclude_user_id: i64,
) -> Result<Option<i64>, AppError> {
    if role != Role::Doctor {
        return Ok(None);
    }
    let Some(doctor_id) = doctor_id else {
        return Err(AppError::Domain {
            code: "DOCTOR_LINK_REQUIRED",
            message: "Pick the doctor this account belongs to".into(),
        });
    };
    match doctor_repo::find_by_id(connection, doctor_id)? {
        Some(doctor) if doctor.active => {}
        Some(_) => {
            return Err(AppError::Domain {
                code: "DOCTOR_INACTIVE",
                message: "That doctor is inactive".into(),
            })
        }
        None => return Err(AppError::NotFound(format!("doctor {doctor_id}"))),
    }
    let linked: i64 = connection.query_row(
        "SELECT COUNT(*) FROM users WHERE doctor_id = ?1 AND active = 1 AND id != ?2",
        rusqlite::params![doctor_id, exclude_user_id],
        |row| row.get(0),
    )?;
    if linked > 0 {
        return Err(AppError::Domain {
            code: "DOCTOR_ALREADY_LINKED",
            message: "Another active account is already linked to that doctor".into(),
        });
    }
    Ok(Some(doctor_id))
}

/// A nurse login is ward-scoped through its staff record, so it needs one:
/// an active staff member with an assigned ward.
fn ensure_nurse_ward(
    connection: &rusqlite::Connection,
    role: Role,
    staff_id: Option<i64>,
) -> Result<(), AppError> {
    if role != Role::Nurse {
        return Ok(());
    }
    let Some(staff_id) = staff_id else {
        return Err(AppError::Domain {
            code: "STAFF_LINK_REQUIRED",
            message: "Link this nurse account to a staff record".into(),
        });
    };
    let staff = staff_repo::find_by_id(connection, staff_id)?
        .ok_or_else(|| AppError::NotFound(format!("staff {staff_id}")))?;
    if !staff.active {
        return Err(AppError::Domain {
            code: "STAFF_INACTIVE",
            message: "That staff record is inactive".into(),
        });
    }
    if staff.assigned_ward_id.is_none() {
        return Err(AppError::Domain {
            code: "WARD_ASSIGNMENT_REQUIRED",
            message: "Assign a ward on this nurse's staff record first (Settings → Staff)".into(),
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
