use serde::{Deserialize, Serialize};

/// Attendance actions a QR scan, a typed station code or an admin override
/// can perform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttendanceAction {
    CheckIn,
    CheckOut,
    Pause,
    Resume,
    ShiftClose,
}

impl AttendanceAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CheckIn => "check_in",
            Self::CheckOut => "check_out",
            Self::Pause => "pause",
            Self::Resume => "resume",
            Self::ShiftClose => "shift_close",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "check_in" => Self::CheckIn,
            "check_out" => Self::CheckOut,
            "pause" => Self::Pause,
            "resume" => Self::Resume,
            "shift_close" => Self::ShiftClose,
            _ => return None,
        })
    }
}

/// The QR settings every client may read (Settings → Attendance edits them).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QrSettings {
    pub enabled: bool,
    pub ttl_seconds: i64,
    pub refresh_seconds: i64,
    pub require_lan: bool,
    pub otp_fallback: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueQrToken {
    pub device_id: String,
}

/// What the attendance station shows. `payload` is what the QR encodes
/// (base64 of the JSON the phone reads); `manual_code` is the typed fallback.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QrToken {
    pub id: i64,
    pub device_id: String,
    pub manual_code: String,
    pub created_at: String,
    pub expires_at: String,
    pub ttl_seconds: i64,
    pub refresh_seconds: i64,
    pub server: Option<String>,
    pub payload: String,
    pub qr_data_url: String,
}

/// A phone scan (`token` from the QR) or a typed 6-digit station `code`.
/// Without `action` the server picks one from the person's state, or answers
/// `QR_ACTION_REQUIRED` (token not spent) with the choices.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanQr {
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub action: Option<AttendanceAction>,
    /// Shift close only: the cash counted.
    #[serde(default)]
    pub closing_cash_paise: Option<i64>,
    #[serde(default)]
    pub notes: Option<String>,
    /// Pause only: break | emergency | leaving-premises | other (default break).
    #[serde(default)]
    pub pause_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkedToday {
    pub worked_minutes: i64,
    pub is_checked_in: bool,
    pub is_paused: bool,
    /// UTC; the start of the running (unpaused) stretch.
    pub current_session_started_at: Option<String>,
}

/// "Where am I?" for the phone and the desktop duty button.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceState {
    pub checked_in: bool,
    pub paused: bool,
    pub check_in_at: Option<String>,
    pub shift_id: Option<i64>,
    /// active | paused | orphaned, for the person's own open shift.
    pub shift_state: Option<String>,
    pub worked: WorkedToday,
    /// What a scan right now could do; one entry = picked automatically.
    pub choices: Vec<AttendanceAction>,
    pub pending_override: Option<OverrideRequest>,
    pub qr_enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub action: AttendanceAction,
    pub message: String,
    pub state: AttendanceState,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverrideRequest {
    pub id: i64,
    pub user_id: i64,
    pub full_name: String,
    pub username: String,
    pub action: String,
    pub reason: Option<String>,
    pub shift_id: Option<i64>,
    pub closing_cash_paise: Option<i64>,
    pub status: String,
    pub requested_at: String,
    pub decided_at: Option<String>,
    pub decided_by_name: Option<String>,
    pub decision_note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestOverride {
    pub action: AttendanceAction,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub closing_cash_paise: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecideOverride {
    pub id: i64,
    pub approve: bool,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListOverrides {
    #[serde(default)]
    pub pending_only: bool,
}
