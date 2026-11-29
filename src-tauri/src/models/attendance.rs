use serde::{Deserialize, Serialize};

/// One check-in/check-out pair. Timestamps are UTC `YYYY-MM-DD HH:MM:SS`
/// (SQLite `datetime('now')`); `business_date` is the server's local date.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attendance {
    pub id: i64,
    pub user_id: i64,
    pub business_date: String,
    pub check_in_at: String,
    pub check_out_at: Option<String>,
    pub check_in_ip: Option<String>,
    pub check_out_ip: Option<String>,
    pub worked_minutes: Option<i64>,
}

/// Attendance with the staff member's name, for admin date-range listings.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceRecord {
    #[serde(flatten)]
    pub attendance: Attendance,
    pub full_name: String,
    pub role_label: String,
    /// True when the check-out was released with a shift-close code.
    pub shift_close_otp_used: bool,
}

/// One active user and their latest attendance for a date (none = not in).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceRosterRow {
    pub user_id: i64,
    pub username: String,
    pub full_name: String,
    pub role_code: String,
    pub role_label: String,
    pub attendance: Option<Attendance>,
}

/// Returned once, to the reception/admin who generated it, so they can read
/// it out. It is never listed again.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftCloseOtp {
    pub id: i64,
    pub user_id: i64,
    pub code: String,
    pub expires_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateShiftCloseOtp {
    #[serde(alias = "user_id")]
    pub user_id: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckOut {
    #[serde(alias = "otp_code")]
    pub otp_code: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceRange {
    pub from: String,
    pub to: String,
}
