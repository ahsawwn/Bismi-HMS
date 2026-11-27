use serde::{Deserialize, Serialize};

use crate::errors::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Reception,
    Doctor,
    Lab,
    Pharmacy,
    Accountant,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Reception => "reception",
            Self::Doctor => "doctor",
            Self::Lab => "lab",
            Self::Pharmacy => "pharmacy",
            Self::Accountant => "accountant",
        }
    }

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            Self::Admin => "Admin",
            Self::Reception => "Reception",
            Self::Doctor => "Doctor",
            Self::Lab => "Lab",
            Self::Pharmacy => "Pharmacy",
            Self::Accountant => "Accountant",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "admin" => Some(Self::Admin),
            "reception" => Some(Self::Reception),
            "doctor" => Some(Self::Doctor),
            "lab" => Some(Self::Lab),
            "pharmacy" => Some(Self::Pharmacy),
            "accountant" => Some(Self::Accountant),
            _ => None,
        }
    }

    /// One explicit enforcement point for the role matrix in docs/architecture.md.
    #[allow(dead_code)]
    pub fn require_for(self, actual: Self) -> Result<(), AppError> {
        if self == actual {
            Ok(())
        } else {
            Err(AppError::Domain {
                code: "FORBIDDEN",
                message: "Your role does not allow this action".into(),
            })
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i64,
    pub username: String,
    pub full_name: String,
    #[serde(skip)]
    pub password_hash: String,
    pub role: Role,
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
    pub staff_id: Option<i64>,
    pub doctor_id: Option<i64>,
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
    pub role: Role,
    #[serde(default)]
    pub staff_id: Option<i64>,
    #[serde(default)]
    pub doctor_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUser {
    pub full_name: String,
    pub role: Role,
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
