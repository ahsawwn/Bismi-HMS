use serde::Serialize;

/// Admin-only live operations snapshot. Counts only — no money.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnerOps {
    pub business_date: String,
    pub shift: Option<OwnerShift>,
    pub doctors: Vec<DoctorTokens>,
    pub lab_pending: i64,
    pub print_pending: i64,
    /// Placeholder until IV tracking lands (Session 3).
    pub iv_running: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnerShift {
    pub shift_type: String,
    pub opened_at: String,
    pub opened_by: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorTokens {
    pub doctor_id: i64,
    pub doctor_name: String,
    pub waiting: i64,
    pub in_consult: i64,
    pub done: i64,
}
