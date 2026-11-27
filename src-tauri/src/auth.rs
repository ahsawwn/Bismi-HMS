use crate::db::AppState;
use crate::errors::AppError;
use crate::models::user::{Role, SessionUser};
use crate::services::session_service;

/// The role matrix lives once in docs/architecture.md. These are its Rust
/// spellings; every command picks the narrowest list that applies.
pub const ALL_ROLES: [Role; 6] = [
    Role::Admin,
    Role::Reception,
    Role::Doctor,
    Role::Lab,
    Role::Pharmacy,
    Role::Accountant,
];
pub const ADMIN_ONLY: [Role; 1] = [Role::Admin];
pub const DESK_ROLES: [Role; 2] = [Role::Admin, Role::Reception];
pub const FINANCE_ROLES: [Role; 3] = [Role::Admin, Role::Reception, Role::Accountant];
pub const CLINICAL_READ_ROLES: [Role; 3] = [Role::Admin, Role::Reception, Role::Doctor];
pub const PRESCRIBER_ROLES: [Role; 3] = [Role::Admin, Role::Reception, Role::Doctor];
pub const LAB_ROLES: [Role; 2] = [Role::Admin, Role::Lab];
pub const LAB_READ_ROLES: [Role; 4] = [Role::Admin, Role::Reception, Role::Doctor, Role::Lab];
pub const PHARMACY_ROLES: [Role; 2] = [Role::Admin, Role::Pharmacy];

pub fn require_any(state: &AppState, allowed: &[Role]) -> Result<SessionUser, AppError> {
    session_service::authenticate(&state.db_path, &state.session, allowed)
}

pub fn require_authenticated(state: &AppState) -> Result<SessionUser, AppError> {
    require_any(state, &ALL_ROLES)
}

pub fn clear_session(state: &AppState) -> Result<(), AppError> {
    session_service::clear(state)
}

pub fn current_session(state: &AppState) -> Result<Option<SessionUser>, AppError> {
    session_service::current(&state.db_path, &state.session)
}
