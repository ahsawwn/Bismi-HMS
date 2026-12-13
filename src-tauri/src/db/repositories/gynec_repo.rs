//! SQL for pregnancies, ANC visits, deliveries and the pregnancy drug list.
//! Ultrasound reports are in `ultrasound_repo`.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::gynec::{AncInput, AncVisit, CommonDrug, Delivery, DeliveryInput, SurgeryRef};

/// Raw pregnancy row; the service adds the code and gestation.
#[derive(Debug, Clone)]
pub struct PregnancyRow {
    pub id: i64,
    pub patient_id: i64,
    pub lmp_date: String,
    pub edd_date: String,
    pub edd_by_scan: Option<String>,
    pub gravida: i64,
    pub para: i64,
    pub abortions: i64,
    pub living: i64,
    pub blood_group: Option<String>,
    pub high_risk: bool,
    pub high_risk_reasons: Option<String>,
    pub status: String,
    pub status_note: Option<String>,
    pub closed_at: Option<String>,
    pub created_at: String,
}

const PREGNANCY: &str = "id, patient_id, lmp_date, edd_date, edd_by_scan, gravida, para, abortions, living, \
     blood_group, high_risk, high_risk_reasons, status, status_note, closed_at, created_at";

fn pregnancy_row(row: &Row<'_>) -> rusqlite::Result<PregnancyRow> {
    Ok(PregnancyRow {
        id: row.get(0)?,
        patient_id: row.get(1)?,
        lmp_date: row.get(2)?,
        edd_date: row.get(3)?,
        edd_by_scan: row.get(4)?,
        gravida: row.get(5)?,
        para: row.get(6)?,
        abortions: row.get(7)?,
        living: row.get(8)?,
        blood_group: row.get(9)?,
        high_risk: row.get::<_, i64>(10)? != 0,
        high_risk_reasons: row.get(11)?,
        status: row.get(12)?,
        status_note: row.get(13)?,
        closed_at: row.get(14)?,
        created_at: row.get(15)?,
    })
}

pub struct NewPregnancy<'a> {
    pub patient_id: i64,
    pub lmp_date: &'a str,
    pub edd_date: &'a str,
    pub edd_by_scan: Option<&'a str>,
    pub gravida: i64,
    pub para: i64,
    pub abortions: i64,
    pub living: i64,
    pub blood_group: Option<&'a str>,
    pub high_risk: bool,
    pub high_risk_reasons: &'a str,
}

pub fn insert_pregnancy(conn: &Connection, p: &NewPregnancy<'_>, user_id: i64) -> Result<i64, AppError> {
    conn.execute(
        "INSERT INTO pregnancies (patient_id, lmp_date, edd_date, gravida, para, abortions, living,
           blood_group, high_risk, high_risk_reasons, created_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![p.patient_id, p.lmp_date, p.edd_date, p.gravida, p.para, p.abortions, p.living,
            p.blood_group, i64::from(p.high_risk), p.high_risk_reasons, user_id],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn update_pregnancy(conn: &Connection, id: i64, p: &NewPregnancy<'_>) -> Result<(), AppError> {
    conn.execute(
        "UPDATE pregnancies SET lmp_date = ?2, edd_date = ?3, edd_by_scan = ?4, gravida = ?5, para = ?6,
           abortions = ?7, living = ?8, blood_group = ?9, high_risk = ?10, high_risk_reasons = ?11
         WHERE id = ?1",
        params![id, p.lmp_date, p.edd_date, p.edd_by_scan, p.gravida, p.para, p.abortions, p.living,
            p.blood_group, i64::from(p.high_risk), p.high_risk_reasons],
    )?;
    Ok(())
}

pub fn set_scan_edd(conn: &Connection, id: i64, edd: &str) -> Result<(), AppError> {
    conn.execute("UPDATE pregnancies SET edd_by_scan = ?2 WHERE id = ?1", params![id, edd])?;
    Ok(())
}

pub fn close_pregnancy(conn: &Connection, id: i64, status: &str, note: Option<&str>) -> Result<(), AppError> {
    conn.execute(
        "UPDATE pregnancies SET status = ?2, status_note = ?3, closed_at = datetime('now')
          WHERE id = ?1 AND status = 'active'",
        params![id, status, note],
    )?;
    Ok(())
}

pub fn find_pregnancy(conn: &Connection, id: i64) -> Result<Option<PregnancyRow>, AppError> {
    let sql = format!("SELECT {PREGNANCY} FROM pregnancies WHERE id = ?1");
    Ok(conn.query_row(&sql, params![id], pregnancy_row).optional()?)
}

pub fn active_pregnancy(conn: &Connection, patient_id: i64) -> Result<Option<PregnancyRow>, AppError> {
    let sql = format!("SELECT {PREGNANCY} FROM pregnancies WHERE patient_id = ?1 AND status = 'active'");
    Ok(conn.query_row(&sql, params![patient_id], pregnancy_row).optional()?)
}

/// Newest first.
pub fn list_pregnancies(conn: &Connection, patient_id: i64) -> Result<Vec<PregnancyRow>, AppError> {
    let sql = format!("SELECT {PREGNANCY} FROM pregnancies WHERE patient_id = ?1 ORDER BY id DESC");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![patient_id], pregnancy_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

// ===== ANC =====

const ANC: &str = "a.id, a.pregnancy_id, a.visit_id, a.gestation_weeks, a.gestation_days, a.fundal_height_cm,
     a.fetal_heart_rate, a.presentation, a.weight_kg, a.bp_systolic, a.bp_diastolic, a.edema, a.proteinuria,
     a.hemoglobin, a.fetal_movement, a.ultrasound_advised, a.notes, a.created_at, a.updated_at, d.name";

fn anc_row(row: &Row<'_>) -> rusqlite::Result<AncVisit> {
    Ok(AncVisit {
        id: row.get(0)?,
        pregnancy_id: row.get(1)?,
        visit_id: row.get(2)?,
        gestation_weeks: row.get(3)?,
        gestation_days: row.get(4)?,
        values: AncInput {
            fundal_height_cm: row.get(5)?,
            fetal_heart_rate: row.get(6)?,
            presentation: row.get(7)?,
            weight_kg: row.get(8)?,
            bp_systolic: row.get(9)?,
            bp_diastolic: row.get(10)?,
            edema: row.get(11)?,
            proteinuria: row.get(12)?,
            hemoglobin: row.get(13)?,
            fetal_movement: row.get(14)?,
            ultrasound_advised: row.get::<_, i64>(15)? != 0,
            notes: row.get(16)?,
        },
        created_at: row.get(17)?,
        updated_at: row.get(18)?,
        doctor_name: row.get(19)?,
    })
}

const ANC_FROM: &str =
    "FROM anc_visits a JOIN visits v ON v.id = a.visit_id LEFT JOIN doctors d ON d.id = v.doctor_id";

/// Insert or update the one ANC row of this pregnancy for this consult.
pub fn upsert_anc(
    conn: &Connection,
    pregnancy_id: i64,
    visit_id: i64,
    gestation: Option<(i64, i64)>,
    v: &AncInput,
    user_id: i64,
) -> Result<AncVisit, AppError> {
    conn.execute(
        "INSERT INTO anc_visits (pregnancy_id, visit_id, gestation_weeks, gestation_days, fundal_height_cm,
           fetal_heart_rate, presentation, weight_kg, bp_systolic, bp_diastolic, edema, proteinuria,
           hemoglobin, fetal_movement, ultrasound_advised, notes, recorded_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)
         ON CONFLICT (pregnancy_id, visit_id) DO UPDATE SET
           gestation_weeks = excluded.gestation_weeks, gestation_days = excluded.gestation_days,
           fundal_height_cm = excluded.fundal_height_cm, fetal_heart_rate = excluded.fetal_heart_rate,
           presentation = excluded.presentation, weight_kg = excluded.weight_kg,
           bp_systolic = excluded.bp_systolic, bp_diastolic = excluded.bp_diastolic,
           edema = excluded.edema, proteinuria = excluded.proteinuria, hemoglobin = excluded.hemoglobin,
           fetal_movement = excluded.fetal_movement, ultrasound_advised = excluded.ultrasound_advised,
           notes = excluded.notes, recorded_by = excluded.recorded_by, updated_at = datetime('now')",
        params![pregnancy_id, visit_id, gestation.map(|g| g.0), gestation.map(|g| g.1),
            v.fundal_height_cm, v.fetal_heart_rate, v.presentation, v.weight_kg, v.bp_systolic,
            v.bp_diastolic, v.edema, v.proteinuria, v.hemoglobin, v.fetal_movement,
            i64::from(v.ultrasound_advised), v.notes, user_id],
    )?;
    anc_for_visit(conn, pregnancy_id, visit_id)?.ok_or_else(|| AppError::NotFound("ANC visit".into()))
}

pub fn anc_for_visit(conn: &Connection, pregnancy_id: i64, visit_id: i64) -> Result<Option<AncVisit>, AppError> {
    let sql = format!("SELECT {ANC} {ANC_FROM} WHERE a.pregnancy_id = ?1 AND a.visit_id = ?2");
    Ok(conn.query_row(&sql, params![pregnancy_id, visit_id], anc_row).optional()?)
}

/// Oldest first, as the ANC card reads.
pub fn list_anc(conn: &Connection, pregnancy_id: i64) -> Result<Vec<AncVisit>, AppError> {
    let sql = format!("SELECT {ANC} {ANC_FROM} WHERE a.pregnancy_id = ?1 ORDER BY a.created_at, a.id");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![pregnancy_id], anc_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

// ===== Deliveries =====

pub fn insert_delivery(conn: &Connection, pregnancy_id: i64, d: &DeliveryInput, user_id: i64) -> Result<i64, AppError> {
    conn.execute(
        "INSERT INTO deliveries (pregnancy_id, surgery_id, delivery_date, delivery_type, outcome,
           baby_weight_grams, apgar_1min, apgar_5min, sex, complications, blood_loss_ml, notes, delivered_by)
         VALUES (?1, ?2, COALESCE(?3, datetime('now')), ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![pregnancy_id, d.surgery_id, d.delivery_date, d.delivery_type, d.outcome,
            d.baby_weight_grams, d.apgar_1min, d.apgar_5min, d.sex, d.complications,
            d.blood_loss_ml, d.notes, user_id],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn list_deliveries(conn: &Connection, pregnancy_id: i64) -> Result<Vec<Delivery>, AppError> {
    let mut statement = conn.prepare(
        "SELECT d.id, d.pregnancy_id, d.surgery_id, d.delivery_date, d.delivery_type, d.outcome,
                d.baby_weight_grams, d.apgar_1min, d.apgar_5min, d.sex, d.complications, d.blood_loss_ml,
                d.notes, u.display_name, s.procedure_name, d.created_at
           FROM deliveries d
           LEFT JOIN users u ON u.id = d.delivered_by
           LEFT JOIN surgeries s ON s.id = d.surgery_id
          WHERE d.pregnancy_id = ?1 ORDER BY d.id",
    )?;
    let rows = statement.query_map(params![pregnancy_id], |row| {
        Ok(Delivery {
            id: row.get(0)?,
            pregnancy_id: row.get(1)?,
            values: DeliveryInput {
                surgery_id: row.get(2)?,
                delivery_date: row.get(3)?,
                delivery_type: row.get(4)?,
                outcome: row.get(5)?,
                baby_weight_grams: row.get(6)?,
                apgar_1min: row.get(7)?,
                apgar_5min: row.get(8)?,
                sex: row.get(9)?,
                complications: row.get(10)?,
                blood_loss_ml: row.get(11)?,
                notes: row.get(12)?,
            },
            delivered_by_name: row.get(13)?,
            surgery_procedure: row.get(14)?,
            created_at: row.get(15)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// The patient's surgeries scheduled on or after `since` (the LMP).
pub fn patient_surgeries(conn: &Connection, patient_id: i64, since: &str) -> Result<Vec<SurgeryRef>, AppError> {
    let mut statement = conn.prepare(
        "SELECT s.id, s.procedure_name, s.scheduled_date, s.status
           FROM surgeries s JOIN visits v ON v.id = s.visit_id
          WHERE v.patient_id = ?1 AND s.scheduled_date >= ?2
          ORDER BY s.scheduled_date DESC, s.id DESC",
    )?;
    let rows = statement.query_map(params![patient_id, since], |row| {
        Ok(SurgeryRef { id: row.get(0)?, procedure_name: row.get(1)?, scheduled_date: row.get(2)?, status: row.get(3)? })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn surgery_patient(conn: &Connection, surgery_id: i64) -> Result<Option<Option<i64>>, AppError> {
    Ok(conn
        .query_row(
            "SELECT v.patient_id FROM surgeries s JOIN visits v ON v.id = s.visit_id WHERE s.id = ?1",
            params![surgery_id],
            |row| row.get(0),
        )
        .optional()?)
}

// ===== Drugs =====

pub fn active_drugs(conn: &Connection) -> Result<Vec<CommonDrug>, AppError> {
    // is_generic_entry = 1 rows (bulk-imported generic-only catalogue entries,
    // migration 060) carry no pregnancy category of their own and must stay
    // out of this matcher: a generic-only row's `name` equals the generic
    // text, which would satisfy the brand-prefix rule and outrank a real
    // branded drug's weaker generic-contains match, replacing a real
    // category with "unknown". Generic matching already works through each
    // branded row's own generic_name column.
    let mut statement = conn.prepare(
        "SELECT name, generic_name, pregnancy_category, late_pregnancy_category, pregnancy_note
           FROM common_drugs WHERE active = 1 AND COALESCE(is_generic_entry, 0) = 0",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(CommonDrug {
            name: row.get(0)?,
            generic_name: row.get(1)?,
            category: row.get(2)?,
            late_category: row.get(3)?,
            note: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
