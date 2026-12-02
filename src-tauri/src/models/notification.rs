use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorNotification {
    pub id: i64,
    pub doctor_id: i64,
    pub token_id: Option<i64>,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub read_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDoctorNotification {
    pub doctor_id: i64,
    pub token_id: Option<i64>,
    pub kind: String,
    pub title: String,
    pub body: String,
}

/// One row of the per-user notification center (`notification_queue`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppNotification {
    pub id: i64,
    pub user_id: i64,
    pub sender_user_id: Option<i64>,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub payload: serde_json::Value,
    pub scheduled_for: String,
    pub read_at: Option<String>,
    pub created_at: String,
}

/// What every notification creator hands to `enqueue_and_broadcast`.
#[derive(Debug, Clone)]
pub struct NewNotification {
    pub user_id: i64,
    pub sender_user_id: Option<i64>,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub payload: serde_json::Value,
    /// SQLite UTC `YYYY-MM-DD HH:MM:SS`; `None` means now.
    pub scheduled_for: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationListQuery {
    pub limit: Option<i64>,
    pub before_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CallStaffInput {
    pub target_user_id: i64,
    pub message: String,
    pub visit_id: Option<i64>,
    /// Rings the full-screen call on the target's phone (`staff_call_urgent`).
    #[serde(default)]
    pub urgent: bool,
}

/// Calls every active user of one role (`reception`, `lab`) or everyone
/// (`all`, the Emergency preset).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CallRoleInput {
    pub role: String,
    pub message: String,
    pub visit_id: Option<i64>,
    #[serde(default)]
    pub urgent: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleCallSent {
    pub sent: i64,
}

/// A colleague a doctor may call: active, and never the caller.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CallTarget {
    pub id: i64,
    pub full_name: String,
    pub role_label: String,
}
