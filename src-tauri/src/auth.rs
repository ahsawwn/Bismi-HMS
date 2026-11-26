use crate::db::AppState;
use crate::errors::AppError;
use crate::models::user::{Role, SessionUser};

/// Roles allowed to perform an action. Keep this list explicit at every command.
pub const ALL_ROLES: [Role; 3] = [Role::Admin, Role::Manager, Role::Cashier];
pub const MANAGEMENT_ROLES: [Role; 2] = [Role::Admin, Role::Manager];
pub const ADMIN_ONLY: [Role; 1] = [Role::Admin];

pub fn require_any(state: &AppState, allowed: &[Role]) -> Result<SessionUser, AppError> {
    let guard = state
        .session
        .lock()
        .map_err(|_| AppError::Domain {
            code: "SESSION_ERROR",
            message: "Session state is unavailable".into(),
        })?;
    let Some(user) = guard.clone() else {
        return Err(AppError::Domain {
            code: "UNAUTHORIZED",
            message: "Please sign in to continue".into(),
        });
    };
    if !allowed.contains(&user.role) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Your role does not allow this action".into(),
        });
    }
    Ok(user)
}

pub fn require_authenticated(state: &AppState) -> Result<SessionUser, AppError> {
    require_any(state, &ALL_ROLES)
}

pub fn set_session(state: &AppState, user: SessionUser) -> Result<(), AppError> {
    let mut guard = state.session.lock().map_err(|_| AppError::Domain {
        code: "SESSION_ERROR",
        message: "Session state is unavailable".into(),
    })?;
    *guard = Some(user);
    Ok(())
}

pub fn clear_session(state: &AppState) -> Result<(), AppError> {
    let mut guard = state.session.lock().map_err(|_| AppError::Domain {
        code: "SESSION_ERROR",
        message: "Session state is unavailable".into(),
    })?;
    *guard = None;
    Ok(())
}

pub fn current_session(state: &AppState) -> Result<Option<SessionUser>, AppError> {
    let guard = state.session.lock().map_err(|_| AppError::Domain {
        code: "SESSION_ERROR",
        message: "Session state is unavailable".into(),
    })?;
    Ok(guard.clone())
}
