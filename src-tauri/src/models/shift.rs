use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shift {
    pub id: i64,
    pub shift_type: String,
    pub business_date: String,
    pub opened_at: String,
    pub opened_by: Option<String>,
    pub opening_cash_paise: i64,
    pub closed_at: Option<String>,
    pub closed_by: Option<String>,
    pub closing_cash_expected_paise: Option<i64>,
    pub closing_cash_actual_paise: Option<i64>,
    pub notes: Option<String>,
    pub user_id: Option<i64>,
    /// open | paused | closed | abandoned (auto-closed); derived, never stored.
    pub status: String,
    pub paused_at: Option<String>,
    pub pause_reason: Option<String>,
    pub paused_by: Option<String>,
    pub scheduled_start_time: Option<String>,
    pub late_minutes: i64,
    pub total_worked_minutes: i64,
    pub close_reason: Option<String>,
}

/// Shell context for every signed-in role. Deliberately carries no cash amounts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftContext {
    pub id: i64,
    pub shift_type: String,
    pub business_date: String,
    pub opened_at: String,
    /// open | paused. A clinical role sees the newest open shift in the
    /// hospital; a shift-holding role sees only its own.
    pub status: String,
    /// active | paused | orphaned (open, not paused, no running session).
    /// Derived by `shift_service::state_of`, the same predicate `open_shift`
    /// refuses with, so the gate and the server never disagree.
    pub state: String,
    pub own: bool,
    pub paused_at: Option<String>,
    pub pause_reason: Option<String>,
    pub paused_by: Option<String>,
    pub late_minutes: i64,
    pub worked_minutes: i64,
    pub pause_count: i64,
}

/// One stretch of work inside a shift.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftSession {
    pub id: i64,
    pub shift_id: i64,
    pub user_id: i64,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub ended_reason: Option<String>,
    pub opening_cash_paise: Option<i64>,
    pub closing_cash_paise: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftState {
    pub shift_id: i64,
    pub status: String,
    pub is_active: bool,
    pub sessions: Vec<ShiftSession>,
    pub worked_minutes: i64,
    pub pause_count: i64,
    pub late_minutes: i64,
    pub opened_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PauseShift {
    pub shift_id: i64,
    /// break | emergency | leaving-premises | other
    pub reason: String,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeShift {
    pub shift_id: i64,
}

/// Closing a paused or orphaned shift from the recovery dialog. With a cash
/// count it is a normal close (owner + OTP, or admin); without one only an
/// admin may close it, with `notes` as the reason.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloseOrphanedShift {
    pub shift_id: i64,
    pub closing_cash_paise: Option<i64>,
    #[serde(default)]
    pub otp_code: Option<String>,
    #[serde(default)]
    pub qr_code: Option<String>,
    #[serde(default)]
    pub admin_override: bool,
    pub notes: Option<String>,
}

/// One shift on the attendance and shift-history views. Money-free.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftWorkRow {
    pub shift_id: i64,
    pub user_id: Option<i64>,
    pub username: Option<String>,
    pub full_name: Option<String>,
    pub shift_type: String,
    pub business_date: String,
    pub opened_at: String,
    pub closed_at: Option<String>,
    pub status: String,
    pub close_reason: Option<String>,
    pub worked_minutes: i64,
    pub late_minutes: i64,
    pub scheduled_start_time: Option<String>,
    pub session_count: i64,
    pub pause_count: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftWorkQuery {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub user_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenShift {
    pub shift_type: String,
    pub business_date: String,
    pub opened_by: Option<String>,
    pub opening_cash_paise: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloseShift {
    pub shift_id: i64,
    pub actual_cash_paise: i64,
    pub notes: Option<String>,
    /// Reception-issued 6-digit OTP: the fallback while QR attendance is off
    /// or the OTP fallback setting is on.
    #[serde(default)]
    pub otp_code: Option<String>,
    /// The attendance station's QR token or its 6-digit code; required for
    /// everyone except admin while QR attendance is on.
    #[serde(default)]
    pub qr_code: Option<String>,
}

/// Admin-managed label shown in the shift picker. `code` is the stable key
/// stored on historical shifts, so it is immutable after creation.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftDefinition {
    pub id: i64,
    pub code: String,
    pub label: String,
    pub active: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateShiftDefinition {
    pub code: String,
    pub label: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShiftDefinition {
    pub label: String,
    pub active: bool,
    pub sort_order: i64,
}

/// One open or paused shift on the admin oversight page. Money-free.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveShiftRow {
    pub shift_id: i64,
    pub user_id: Option<i64>,
    pub username: Option<String>,
    pub full_name: Option<String>,
    pub role: Option<String>,
    pub shift_type: String,
    pub business_date: String,
    pub opened_at: String,
    /// open | paused
    pub status: String,
    pub paused_at: Option<String>,
    pub pause_reason: Option<String>,
    pub paused_by: Option<String>,
    /// Up to now, including the running session.
    pub worked_minutes: i64,
    /// Start of the running session (UTC), for a live clock; None while paused.
    pub running_since: Option<String>,
    pub late_minutes: i64,
    pub session_count: i64,
}

/// A shift-history row for admins: the work row plus role and cash variance.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftHistoryRow {
    #[serde(flatten)]
    pub work: ShiftWorkRow,
    pub role: Option<String>,
    /// Counted minus expected cash at close; None while open or when not counted.
    pub variance_paise: Option<i64>,
}

/// Whose drawer the caller's money goes to. Money-free.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CashierShift {
    pub shift_id: i64,
    pub user_id: i64,
    pub username: String,
    pub full_name: Option<String>,
    pub opened_at: String,
    /// True when it is the caller's own shift.
    pub own: bool,
}

/// Admin force pause / resume / close: the reason goes into the audit log.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForceShiftAction {
    pub shift_id: i64,
    pub admin_reason: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftRangeQuery {
    pub from_date: String,
    pub to_date: String,
    #[serde(default)]
    pub user_id: Option<i64>,
}
