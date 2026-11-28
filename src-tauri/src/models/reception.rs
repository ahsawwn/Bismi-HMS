use serde::{Deserialize, Serialize};

use crate::models::queue::VisitToken;
use crate::models::visit::Visit;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewReceptionVisit {
    pub patient_id: i64,
    pub doctor_id: i64,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceptionVisitResult {
    pub visit: Visit,
    pub token: VisitToken,
}
