//! Owner ops board: live counts across desk, doctors, lab and print queue.

use std::path::Path;

use crate::db::{
    self,
    repositories::{dashboard_repo, owner_repo, print_request_repo, shift_repo},
};
use crate::errors::AppError;
use crate::models::owner::{OwnerOps, OwnerShift};

pub fn ops(db_path: &Path) -> Result<OwnerOps, AppError> {
    let conn = db::open(db_path)?;
    let business_date = dashboard_repo::local_today(&conn)?;
    let shift = shift_repo::any_open(&conn)?.map(|s| OwnerShift {
        shift_type: s.shift_type,
        opened_at: s.opened_at,
        opened_by: s.opened_by,
    });
    Ok(OwnerOps {
        doctors: owner_repo::tokens_by_doctor(&conn, &business_date)?,
        lab_pending: owner_repo::lab_pending(&conn)?,
        print_pending: print_request_repo::count_pending(&conn)?,
        iv_running: 0,
        business_date,
        shift,
    })
}
