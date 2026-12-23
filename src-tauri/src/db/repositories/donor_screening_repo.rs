//! Donor screening: one row per blood unit, upserted by the bench.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::bloodbank::{DonorScreening, SaveDonorScreeningInput};

const COLUMNS: &str = "s.blood_unit_id, s.hb, s.hb_method, s.hbsag, s.anti_hcv, s.hiv, s.typhidot, \
    s.vdrl, s.mp, s.screened_at, COALESCE(u.display_name, u.username), s.notes";

const FROM: &str = "FROM donor_screenings s LEFT JOIN users u ON u.id = s.screened_by";

fn map(row: &Row<'_>) -> rusqlite::Result<DonorScreening> {
    Ok(DonorScreening {
        blood_unit_id: row.get(0)?,
        hb: row.get(1)?,
        hb_method: row.get(2)?,
        hbsag: row.get(3)?,
        anti_hcv: row.get(4)?,
        hiv: row.get(5)?,
        typhidot: row.get(6)?,
        vdrl: row.get(7)?,
        mp: row.get(8)?,
        screened_at: row.get(9)?,
        screened_by_name: row.get(10)?,
        notes: row.get(11)?,
    })
}

pub fn find_by_unit(connection: &Connection, unit_id: i64) -> Result<Option<DonorScreening>, AppError> {
    let sql = format!("SELECT {COLUMNS} {FROM} WHERE s.blood_unit_id = ?1");
    Ok(connection.query_row(&sql, params![unit_id], map).optional()?)
}

/// One row per unit: insert, or overwrite every screened field on re-entry.
pub fn upsert(connection: &Connection, input: &SaveDonorScreeningInput, by: i64) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO donor_screenings (blood_unit_id, hb, hb_method, hbsag, anti_hcv, hiv, typhidot, vdrl, mp, \
           screened_at, screened_by, notes) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, datetime('now'), ?10, ?11) \
         ON CONFLICT(blood_unit_id) DO UPDATE SET \
           hb = excluded.hb, hb_method = excluded.hb_method, hbsag = excluded.hbsag, \
           anti_hcv = excluded.anti_hcv, hiv = excluded.hiv, typhidot = excluded.typhidot, \
           vdrl = excluded.vdrl, mp = excluded.mp, screened_at = excluded.screened_at, \
           screened_by = excluded.screened_by, notes = excluded.notes",
        params![
            input.blood_unit_id,
            input.hb,
            input.hb_method,
            input.hbsag,
            input.anti_hcv,
            input.hiv,
            input.typhidot,
            input.vdrl,
            input.mp,
            by,
            input.notes,
        ],
    )?;
    Ok(())
}
