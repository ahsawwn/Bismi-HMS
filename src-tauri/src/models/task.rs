use serde::{Deserialize, Serialize};

/// One `staff_tasks` row with display names joined in. Stamps are UTC
/// `YYYY-MM-DD HH:MM:SS` (SQLite `datetime('now')`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffTask {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub priority: String,
    pub target_type: String,
    pub target_user_id: Option<i64>,
    pub target_user_name: Option<String>,
    pub target_role: Option<String>,
    pub target_group_id: Option<i64>,
    pub target_group_name: Option<String>,
    pub target_visit_id: Option<i64>,
    pub patient_name: Option<String>,
    pub target_bed_id: Option<i64>,
    pub bed_number: Option<String>,
    pub ward_id: Option<i64>,
    pub ward_name: Option<String>,
    pub status: String,
    pub assigned_to_user_id: Option<i64>,
    pub assigned_to_name: Option<String>,
    pub accepted_at: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub completed_notes: Option<String>,
    pub created_by: i64,
    pub created_by_name: String,
    pub expires_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskEvent {
    pub id: i64,
    pub task_id: i64,
    pub event_type: String,
    pub actor_user_id: i64,
    pub actor_name: String,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDetail {
    pub task: StaffTask,
    pub events: Vec<TaskEvent>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskInput {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default = "normal")]
    pub priority: String,
    pub target_type: String,
    #[serde(default)]
    pub target_user_id: Option<i64>,
    #[serde(default)]
    pub target_role: Option<String>,
    #[serde(default)]
    pub target_group_id: Option<i64>,
    #[serde(default)]
    pub target_visit_id: Option<i64>,
    #[serde(default)]
    pub target_bed_id: Option<i64>,
    /// Minutes from now; `None` = never expires.
    #[serde(default)]
    pub expires_in_minutes: Option<i64>,
}

fn normal() -> String {
    "normal".into()
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskFilter {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub target_role: Option<String>,
    #[serde(default)]
    pub limit: Option<i64>,
}

/// The phone's three lists in one read.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MyTasks {
    /// Open tasks offered to me (directly, by role, group or broadcast).
    pub open: Vec<StaffTask>,
    /// Assigned to me and not finished (assigned / in progress).
    pub mine: Vec<StaffTask>,
    /// Tasks I created, newest first.
    pub created: Vec<StaffTask>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffGroup {
    pub id: i64,
    pub name: String,
    pub group_type: String,
    pub role: Option<String>,
    pub member_count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskTargetOptions {
    pub users: Vec<TaskTargetUser>,
    pub roles: Vec<&'static str>,
    pub groups: Vec<StaffGroup>,
    pub beds: Vec<TaskOption>,
    /// Open visits of the last two business days.
    pub visits: Vec<TaskOption>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskTargetUser {
    pub id: i64,
    pub full_name: String,
    pub role: String,
    pub role_label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskOption {
    pub id: i64,
    pub label: String,
}
