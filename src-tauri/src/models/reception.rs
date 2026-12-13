use serde::{Deserialize, Serialize};

use crate::models::patient::DeskPatient;
use crate::models::queue::VisitToken;
use crate::models::visit::Visit;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewReceptionVisit {
    /// An existing patient, or `new_patient` to register one in the same step.
    #[serde(default)]
    pub patient_id: Option<i64>,
    #[serde(default)]
    pub new_patient: Option<DeskPatient>,
    /// The desk was told about today's open visit and wants another one.
    #[serde(default)]
    pub allow_second_visit: bool,
    pub doctor_id: i64,
    pub notes: Option<String>,
    /// Who the visit is for, relative to the patient record: `self`, `spouse`,
    /// `child`, `parent` or `other`. Left out (desktop) = not recorded.
    #[serde(default)]
    pub patient_relation: Option<String>,
    /// A home visit (the doctor must have home visits enabled). Its fee earns
    /// the doctor's home-visit share instead of the consultation share.
    #[serde(default)]
    pub home_visit: bool,
    /// Optional nurse (staff id) to accompany a home visit, picked from
    /// `list_on_duty_nurses`. Ignored unless `home_visit` is set.
    #[serde(default)]
    pub home_visit_nurse_staff_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceptionVisitResult {
    pub visit: Visit,
    pub token: VisitToken,
    pub patient_relation: Option<String>,
}
