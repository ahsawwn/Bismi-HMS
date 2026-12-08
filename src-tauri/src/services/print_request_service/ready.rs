//! Finished consults whose prescription can go straight to reception.

use std::path::Path;

use chrono::{Duration, Local};

use crate::db;
use crate::db::repositories::print_ready_repo;
use crate::errors::AppError;
use crate::models::print_request::ReadyPrescription;

/// Older visits stay printable from the visit page; the list does not grow for
/// ever. Same window as the lab reports section.
const RECENT_DAYS: i64 = 3;

/// A prescription is ready once the consult is finished and no lab order on the
/// visit is still in the lab. Printing one is a plain `request_print`
/// (prescriptions need no approval), which takes it off this list.
pub fn list_ready_prescriptions(db_path: &Path) -> Result<Vec<ReadyPrescription>, AppError> {
    let since = (Local::now().date_naive() - Duration::days(RECENT_DAYS - 1))
        .format("%Y-%m-%d")
        .to_string();
    print_ready_repo::list_ready_prescriptions(&db::open(db_path)?, &since)
}
