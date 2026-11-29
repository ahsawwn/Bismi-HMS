use serde::{Deserialize, Serialize};

pub const SHIFT_TYPES: [&str; 4] = ["morning", "evening", "night", "off"];

/// One `duty_rosters` row with the staff member's name for display.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RosterEntry {
    pub id: i64,
    pub staff_id: i64,
    pub staff_name: String,
    pub roster_date: String,
    pub shift_type: String,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub notes: Option<String>,
    pub created_by: Option<i64>,
    pub created_at: String,
    pub reminder_sent_at: Option<String>,
}

/// One row of the week grid: an active staff member and their entries.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffRoster {
    pub staff_id: i64,
    pub staff_name: String,
    pub staff_role: String,
    /// Whether a user account is linked (`users.staff_id`), i.e. whether
    /// roster notifications can reach this person at all.
    pub has_account: bool,
    pub entries: Vec<RosterEntry>,
}

/// Single create-or-update, keyed by (staff, date).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveRosterEntry {
    pub staff_id: i64,
    pub roster_date: String,
    pub shift_type: String,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkRosterInput {
    pub staff_ids: Vec<i64>,
    pub from_date: String,
    pub to_date: String,
    pub shift_type: String,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkRosterResult {
    pub entries: usize,
    pub notifications: usize,
}
