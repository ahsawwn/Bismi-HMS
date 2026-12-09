//! The newest documents across patients, for the phone home screens'
//! "Recent documents" card. Each row passes the same checks as the patient
//! list: the patient-read scope (doctor scope, nurse ward) and the money
//! filter. Rows the actor may not read are skipped, never reported.

use std::collections::HashMap;
use std::path::Path;

use crate::db::{self, repositories::document_repo};
use crate::errors::AppError;
use crate::models::document::RecentDocument;
use crate::models::user::SessionUser;
use crate::services::gynec_service::access;

use super::{kinds, sees_money};

/// How many of the newest rows are looked at to fill the list.
const SCAN: i64 = 300;

pub fn list_recent_documents(db_path: &Path, actor: &SessionUser, limit: Option<i64>) -> Result<Vec<RecentDocument>, AppError> {
    let limit = limit.unwrap_or(5).clamp(1, 20) as usize;
    let conn = db::open(db_path)?;
    let money = sees_money(actor);
    let mut readable: HashMap<i64, bool> = HashMap::new();
    let mut out = Vec::with_capacity(limit);
    for row in document_repo::list_recent(&conn, SCAN)? {
        if out.len() == limit {
            break;
        }
        if !money && kinds::has_money(&row.document.kind) {
            continue;
        }
        let patient_id = row.document.patient_id;
        let allowed = match readable.get(&patient_id) {
            Some(allowed) => *allowed,
            None => {
                let allowed = match access::ensure_patient_read(&conn, actor, patient_id) {
                    Ok(()) => true,
                    // FORBIDDEN, NO_WARD_ASSIGNED: not this actor's patient.
                    Err(AppError::Domain { .. }) => false,
                    Err(other) => return Err(other),
                };
                readable.insert(patient_id, allowed);
                allowed
            }
        };
        if allowed {
            out.push(row);
        }
    }
    Ok(out)
}
