//! Referral orders (lab_orders.is_referral) and what their WhatsApp text needs.

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;

pub fn mark_referral(conn: &Connection, order_id: i64, sample_collected: bool) -> Result<(), AppError> {
    conn.execute(
        "UPDATE lab_orders SET is_referral = 1, referral_sample_collected = ?2 WHERE id = ?1",
        params![order_id, i64::from(sample_collected)],
    )?;
    Ok(())
}

pub fn stamp_shared(conn: &Connection, order_id: i64) -> Result<(), AppError> {
    conn.execute(
        "UPDATE lab_orders SET referral_shared_at = datetime('now') WHERE id = ?1",
        params![order_id],
    )?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct ShareData {
    pub is_referral: bool,
    pub patient_name: String,
    pub cnic: Option<String>,
    pub phone: Option<String>,
    pub doctor_name: Option<String>,
    /// UTC `YYYY-MM-DD HH:MM:SS`.
    pub ordered_at: String,
    pub sample_collected: bool,
    pub tests: Vec<String>,
    /// The order's standing (non-voided) lab charges.
    pub amount_paise: i64,
}

pub fn share_data(conn: &Connection, order_id: i64) -> Result<Option<ShareData>, AppError> {
    let head = conn
        .query_row(
            "SELECT o.is_referral, COALESCE(p.name, v.patient_name), p.cnic, COALESCE(p.phone, v.patient_phone),
                    d.name, o.ordered_at, o.referral_sample_collected
             FROM lab_orders o
             JOIN visits v ON v.id = o.visit_id
             LEFT JOIN patients p ON p.id = v.patient_id
             LEFT JOIN doctors d ON d.id = v.doctor_id
             WHERE o.id = ?1",
            params![order_id],
            |row| {
                Ok(ShareData {
                    is_referral: row.get::<_, i64>(0)? != 0,
                    patient_name: row.get(1)?,
                    cnic: row.get(2)?,
                    phone: row.get(3)?,
                    doctor_name: row.get(4)?,
                    ordered_at: row.get(5)?,
                    sample_collected: row.get::<_, i64>(6)? != 0,
                    tests: Vec::new(),
                    amount_paise: 0,
                })
            },
        )
        .optional()?;
    let Some(mut data) = head else { return Ok(None) };
    let mut statement = conn.prepare(
        "SELECT t.name FROM lab_order_items i JOIN lab_tests t ON t.id = i.lab_test_id
         WHERE i.lab_order_id = ?1 ORDER BY i.id",
    )?;
    data.tests = statement
        .query_map(params![order_id], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    data.amount_paise = conn.query_row(
        "SELECT COALESCE(SUM(c.amount_paise), 0) FROM visit_charges c
         WHERE c.voided_at IS NULL AND c.id IN
           (SELECT charge_id FROM lab_order_items WHERE lab_order_id = ?1 AND charge_id IS NOT NULL)",
        params![order_id],
        |row| row.get(0),
    )?;
    Ok(Some(data))
}
