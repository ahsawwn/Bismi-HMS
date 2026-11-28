use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenStatus {
    Waiting,
    InConsult,
    Done,
    Skipped,
    Cancelled,
}

impl TokenStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::InConsult => "in_consult",
            Self::Done => "done",
            Self::Skipped => "skipped",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitToken {
    pub id: i64,
    pub visit_id: i64,
    pub patient_id: Option<i64>,
    pub patient_name: String,
    pub doctor_id: i64,
    pub doctor_name: String,
    pub token_number: i64,
    pub token_label: String,
    pub business_date: String,
    pub status: TokenStatus,
    pub called_at: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueToken {
    pub visit_id: i64,
    pub doctor_id: i64,
    pub business_date: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueQuery {
    pub business_date: String,
    pub doctor_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetTokenStatus {
    pub id: i64,
    pub status: TokenStatus,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelTokenInput {
    pub id: i64,
    pub reason: String,
}

/// One doctor's lane in the live queue board.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueGroup {
    pub doctor_id: i64,
    pub doctor_name: String,
    pub specialty: Option<String>,
    pub fee_paise: i64,
    pub waiting: Vec<VisitToken>,
    pub in_consult: Option<VisitToken>,
    pub recently_done: Vec<VisitToken>,
    pub skipped: Vec<VisitToken>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueDisplayItem {
    pub token_label: String,
    pub patient_name: String,
    pub doctor_name: String,
    pub status: TokenStatus,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueDisplay {
    pub business_date: String,
    pub message: String,
    pub show_full_name: bool,
    pub items: Vec<QueueDisplayItem>,
}
