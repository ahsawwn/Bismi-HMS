use serde::{Deserialize, Serialize};

use crate::models::role::Capability;

/// The safety profile is defined once in `models::role`; this alias keeps the
/// existing `Role::Doctor` spelling used throughout services and tests.
pub use crate::models::role::RoleProfile as Role;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i64,
    pub username: String,
    pub full_name: String,
    #[serde(skip)]
    pub password_hash: String,
    /// Behavioral safety profile. The JSON name is `roleProfile`.
    pub role: Role,
    /// Editable role definition code; `role` above remains the safety profile.
    pub role_code: String,
    pub role_label: String,
    pub permissions: Vec<Capability>,
    pub staff_id: Option<i64>,
    pub doctor_id: Option<i64>,
    pub active: bool,
    pub must_change_password: bool,
    pub created_at: String,
    pub last_login_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionUser {
    pub id: i64,
    pub username: String,
    pub full_name: String,
    pub role: Role,
    pub role_code: String,
    pub role_label: String,
    pub permissions: Vec<Capability>,
    pub staff_id: Option<i64>,
    pub doctor_id: Option<i64>,
}

#[cfg(test)]
impl SessionUser {
    pub fn test(role: Role, doctor_id: Option<i64>) -> Self {
        Self::test_as(1, "tester", "Tester", role, doctor_id)
    }

    pub fn test_as(
        id: i64,
        username: &str,
        full_name: &str,
        role: Role,
        doctor_id: Option<i64>,
    ) -> Self {
        Self {
            id,
            username: username.into(),
            full_name: full_name.into(),
            role,
            role_code: role.as_str().into(),
            role_label: role.label().into(),
            permissions: Capability::ceiling(role).to_vec(),
            staff_id: None,
            doctor_id,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthStatus {
    pub has_users: bool,
    pub current_user: Option<SessionUser>,
    pub must_change_password: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupAdmin {
    pub username: String,
    pub full_name: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginInput {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUser {
    pub username: String,
    pub full_name: String,
    pub password: String,
    pub role_code: String,
    #[serde(default)]
    pub staff_id: Option<i64>,
    #[serde(default)]
    pub doctor_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUser {
    pub full_name: String,
    pub role_code: String,
    pub active: bool,
    #[serde(default)]
    pub staff_id: Option<i64>,
    #[serde(default)]
    pub doctor_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePassword {
    pub current_password: String,
    pub new_password: String,
}
