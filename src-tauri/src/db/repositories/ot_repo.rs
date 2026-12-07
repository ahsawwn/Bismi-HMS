//! Surgery SQL. Reads alias every column and map by name; money columns are
//! read here and redacted by `ot_service` for roles without desk/finance.

use rusqlite::{params, Connection, OptionalExtension, Row, ToSql};

use crate::db::repositories::token_repo::{label, VISIT_TOKEN_NUMBER};
use crate::errors::AppError;
use crate::models::ot::{OperativeNotesInput, Surgery, SurgeryFilter, SurgeryPlan};

fn select() -> String {
    format!(
        "SELECT s.id, s.visit_id, s.admission_id, v.patient_id AS patient_id, \
           COALESCE(p.name, v.patient_name) AS patient_name, {VISIT_TOKEN_NUMBER} AS token_number, \
           (SELECT w.name || ' / ' || b.bed_number FROM admissions a JOIN beds b ON b.id = a.bed_id \
              JOIN wards w ON w.id = b.ward_id WHERE a.id = s.admission_id) AS ward_bed, \
           s.ot_room_id, r.name AS ot_room_name, s.scheduled_date, s.scheduled_start, \
           COALESCE(s.scheduled_duration_minutes, 60) AS duration, \
           s.primary_surgeon_id, ps.name AS primary_surgeon_name, \
           s.assistant_surgeon_id, asd.name AS assistant_surgeon_name, \
           s.anesthetist_id, an.name AS anesthetist_name, \
           s.scrub_nurse_id, sn.name AS scrub_nurse_name, \
           s.circulating_nurse_id, cn.name AS circulating_nurse_name, \
           s.procedure_name, s.diagnosis, s.anesthesia_type, s.status, \
           COALESCE(su.display_name, su.username) AS scheduled_by_name, s.scheduled_at, \
           s.started_at, s.ended_at, s.actual_duration_minutes, s.pre_op_notes, s.fitness_status, \
           s.consent_confirmed, \
           EXISTS (SELECT 1 FROM surgery_consent_scans cs WHERE cs.surgery_id = s.id) AS has_scan, \
           s.intra_op_findings, s.procedure_performed, s.complications, s.estimated_blood_loss_ml, \
           s.post_op_plan, s.post_op_diet, s.post_op_mobility, s.post_op_drains, s.post_op_follow_up, \
           s.surgeon_signature_at, COALESCE(sg.display_name, sg.username) AS signed_by_name, \
           COALESCE(s.ot_charge_paise, 0) AS ot_charge, COALESCE(s.surgery_charge_paise, 0) AS surgery_charge, \
           COALESCE(s.anesthesia_charge_paise, 0) AS anesthesia_charge, s.notes, s.status_reason, \
           s.status_changed_at, s.postpone_count, \
           (c.signin_completed_at IS NOT NULL) AS signin_done, \
           (c.timeout_completed_at IS NOT NULL) AS timeout_done, \
           (c.signout_completed_at IS NOT NULL) AS signout_done, \
           (SELECT COUNT(*) FROM surgery_blood_requests sb JOIN blood_requests br \
              ON br.id = sb.blood_request_id WHERE sb.surgery_id = s.id \
              AND br.status IN ('pending','matched')) AS pending_blood, \
           (SELECT u.id FROM users u WHERE u.doctor_id = s.primary_surgeon_id AND u.active = 1 \
              ORDER BY u.id LIMIT 1) AS surgeon_user_id, \
           s.created_at \
         FROM surgeries s \
         JOIN visits v ON v.id = s.visit_id \
         LEFT JOIN patients p ON p.id = v.patient_id \
         JOIN ot_rooms r ON r.id = s.ot_room_id \
         JOIN doctors ps ON ps.id = s.primary_surgeon_id \
         LEFT JOIN doctors asd ON asd.id = s.assistant_surgeon_id \
         LEFT JOIN doctors an ON an.id = s.anesthetist_id \
         LEFT JOIN staff sn ON sn.id = s.scrub_nurse_id \
         LEFT JOIN staff cn ON cn.id = s.circulating_nurse_id \
         LEFT JOIN users su ON su.id = s.scheduled_by \
         LEFT JOIN users sg ON sg.id = s.surgeon_signature_by \
         LEFT JOIN surgical_checklists c ON c.surgery_id = s.id"
    )
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<Surgery> {
    Ok(Surgery {
        id: row.get("id")?,
        visit_id: row.get("visit_id")?,
        admission_id: row.get("admission_id")?,
        patient_id: row.get("patient_id")?,
        patient_name: row.get::<_, Option<String>>("patient_name")?.unwrap_or_default(),
        token_label: row.get::<_, Option<i64>>("token_number")?.map(label),
        ward_bed: row.get("ward_bed")?,
        ot_room_id: row.get("ot_room_id")?,
        ot_room_name: row.get("ot_room_name")?,
        scheduled_date: row.get("scheduled_date")?,
        scheduled_start: row.get("scheduled_start")?,
        scheduled_duration_minutes: row.get("duration")?,
        primary_surgeon_id: row.get("primary_surgeon_id")?,
        primary_surgeon_name: row.get("primary_surgeon_name")?,
        assistant_surgeon_id: row.get("assistant_surgeon_id")?,
        assistant_surgeon_name: row.get("assistant_surgeon_name")?,
        anesthetist_id: row.get("anesthetist_id")?,
        anesthetist_name: row.get("anesthetist_name")?,
        scrub_nurse_id: row.get("scrub_nurse_id")?,
        scrub_nurse_name: row.get("scrub_nurse_name")?,
        circulating_nurse_id: row.get("circulating_nurse_id")?,
        circulating_nurse_name: row.get("circulating_nurse_name")?,
        procedure_name: row.get("procedure_name")?,
        diagnosis: row.get("diagnosis")?,
        anesthesia_type: row.get("anesthesia_type")?,
        status: row.get("status")?,
        scheduled_by_name: row.get("scheduled_by_name")?,
        scheduled_at: row.get("scheduled_at")?,
        started_at: row.get("started_at")?,
        ended_at: row.get("ended_at")?,
        actual_duration_minutes: row.get("actual_duration_minutes")?,
        pre_op_notes: row.get("pre_op_notes")?,
        fitness_status: row.get("fitness_status")?,
        consent_confirmed: row.get::<_, i64>("consent_confirmed")? != 0,
        has_consent_scan: row.get::<_, i64>("has_scan")? != 0,
        intra_op_findings: row.get("intra_op_findings")?,
        procedure_performed: row.get("procedure_performed")?,
        complications: row.get("complications")?,
        estimated_blood_loss_ml: row.get("estimated_blood_loss_ml")?,
        post_op_plan: row.get("post_op_plan")?,
        post_op_diet: row.get("post_op_diet")?,
        post_op_mobility: row.get("post_op_mobility")?,
        post_op_drains: row.get("post_op_drains")?,
        post_op_follow_up: row.get("post_op_follow_up")?,
        surgeon_signature_at: row.get("surgeon_signature_at")?,
        surgeon_signature_by_name: row.get("signed_by_name")?,
        ot_charge_paise: Some(row.get("ot_charge")?),
        surgery_charge_paise: Some(row.get("surgery_charge")?),
        anesthesia_charge_paise: Some(row.get("anesthesia_charge")?),
        notes: row.get("notes")?,
        status_reason: row.get("status_reason")?,
        status_changed_at: row.get("status_changed_at")?,
        postpone_count: row.get("postpone_count")?,
        signin_done: row.get::<_, Option<bool>>("signin_done")?.unwrap_or(false),
        timeout_done: row.get::<_, Option<bool>>("timeout_done")?.unwrap_or(false),
        signout_done: row.get::<_, Option<bool>>("signout_done")?.unwrap_or(false),
        pending_blood_requests: row.get("pending_blood")?,
        primary_surgeon_user_id: row.get("surgeon_user_id")?,
        created_at: row.get("created_at")?,
    })
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<Surgery>, AppError> {
    let sql = format!("{} WHERE s.id = ?1", select());
    Ok(connection.query_row(&sql, params![id], map_row).optional()?)
}

pub fn list(connection: &Connection, filter: &SurgeryFilter) -> Result<Vec<Surgery>, AppError> {
    let mut sql = format!("{} WHERE 1 = 1", select());
    let mut values: Vec<Box<dyn ToSql>> = Vec::new();
    let mut push = |clause: &str, value: Box<dyn ToSql>, sql: &mut String| {
        values.push(value);
        sql.push_str(&clause.replace('?', &format!("?{}", values.len())));
    };
    if let Some(from) = filter.from.as_deref().filter(|v| !v.is_empty()) {
        push(" AND s.scheduled_date >= ?", Box::new(from.to_owned()), &mut sql);
    }
    if let Some(to) = filter.to.as_deref().filter(|v| !v.is_empty()) {
        push(" AND s.scheduled_date <= ?", Box::new(to.to_owned()), &mut sql);
    }
    if let Some(status) = filter.status.as_deref().filter(|v| !v.is_empty()) {
        push(" AND s.status = ?", Box::new(status.to_owned()), &mut sql);
    }
    if let Some(room) = filter.ot_room_id {
        push(" AND s.ot_room_id = ?", Box::new(room), &mut sql);
    }
    if let Some(visit) = filter.visit_id {
        push(" AND s.visit_id = ?", Box::new(visit), &mut sql);
    }
    if let Some(patient) = filter.patient_id {
        push(" AND v.patient_id = ?", Box::new(patient), &mut sql);
    }
    if let Some(admission) = filter.admission_id {
        push(" AND s.admission_id = ?", Box::new(admission), &mut sql);
    }
    sql.push_str(" ORDER BY s.scheduled_date DESC, s.scheduled_start, s.id LIMIT 500");
    let mut statement = connection.prepare(&sql)?;
    let refs: Vec<&dyn ToSql> = values.iter().map(|value| value.as_ref()).collect();
    let rows = statement.query_map(refs.as_slice(), map_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// (id, date, start, duration minutes)
pub type Booking = (i64, String, Option<String>, i64);

/// Bookings in a room on the given dates that hold time (not cancelled):
/// (id, date, start, duration).
pub fn room_bookings(
    connection: &Connection,
    room_id: i64,
    dates: &[String],
) -> Result<Vec<Booking>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, scheduled_date, scheduled_start, COALESCE(scheduled_duration_minutes, 60) \
         FROM surgeries WHERE ot_room_id = ?1 AND status <> 'cancelled' \
         AND scheduled_date IN (?2, ?3, ?4)",
    )?;
    let rows = statement.query_map(params![room_id, dates[0], dates[1], dates[2]], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn insert(
    connection: &Connection,
    visit_id: i64,
    admission_id: Option<i64>,
    plan: &SurgeryPlan,
    duration: i64,
    scheduled_by: i64,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO surgeries (visit_id, admission_id, ot_room_id, scheduled_date, scheduled_start, \
           scheduled_duration_minutes, primary_surgeon_id, assistant_surgeon_id, anesthetist_id, \
           scrub_nurse_id, circulating_nurse_id, procedure_name, diagnosis, anesthesia_type, \
           pre_op_notes, fitness_status, consent_confirmed, notes, scheduled_by) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
        params![
            visit_id, admission_id, plan.ot_room_id, plan.scheduled_date, plan.scheduled_start, duration,
            plan.primary_surgeon_id, plan.assistant_surgeon_id, plan.anesthetist_id, plan.scrub_nurse_id,
            plan.circulating_nurse_id, plan.procedure_name.trim(), plan.diagnosis, plan.anesthesia_type,
            plan.pre_op_notes, plan.fitness_status, plan.consent_confirmed, plan.notes, scheduled_by
        ],
    )?;
    let id = connection.last_insert_rowid();
    connection.execute("INSERT INTO surgical_checklists (surgery_id) VALUES (?1)", params![id])?;
    Ok(id)
}

pub fn update_plan(connection: &Connection, id: i64, plan: &SurgeryPlan, duration: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE surgeries SET ot_room_id = ?2, scheduled_date = ?3, scheduled_start = ?4, \
           scheduled_duration_minutes = ?5, primary_surgeon_id = ?6, assistant_surgeon_id = ?7, \
           anesthetist_id = ?8, scrub_nurse_id = ?9, circulating_nurse_id = ?10, procedure_name = ?11, \
           diagnosis = ?12, anesthesia_type = ?13, pre_op_notes = ?14, fitness_status = ?15, \
           consent_confirmed = ?16, notes = ?17, updated_at = datetime('now') WHERE id = ?1",
        params![
            id, plan.ot_room_id, plan.scheduled_date, plan.scheduled_start, duration, plan.primary_surgeon_id,
            plan.assistant_surgeon_id, plan.anesthetist_id, plan.scrub_nurse_id, plan.circulating_nurse_id,
            plan.procedure_name.trim(), plan.diagnosis, plan.anesthesia_type, plan.pre_op_notes,
            plan.fitness_status, plan.consent_confirmed, plan.notes
        ],
    )?;
    Ok(())
}

pub fn reschedule(connection: &Connection, id: i64, date: &str, start: &str, room_id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE surgeries SET scheduled_date = ?2, scheduled_start = ?3, ot_room_id = ?4, \
         updated_at = datetime('now') WHERE id = ?1",
        params![id, date, start, room_id],
    )?;
    Ok(())
}

/// Compare-and-set on status; false when someone else moved it first.
pub fn set_status(
    connection: &Connection,
    id: i64,
    from: &[&str],
    to: &str,
    actor: i64,
    reason: Option<&str>,
) -> Result<bool, AppError> {
    let list = from.iter().map(|s| format!("'{s}'")).collect::<Vec<_>>().join(",");
    let sql = format!(
        "UPDATE surgeries SET status = ?2, status_changed_at = datetime('now'), status_changed_by = ?3, \
         status_reason = COALESCE(?4, status_reason), updated_at = datetime('now'), \
         started_at = CASE WHEN ?2 = 'in_progress' THEN datetime('now') ELSE started_at END, \
         ended_at = CASE WHEN ?2 = 'completed' THEN datetime('now') ELSE ended_at END, \
         actual_duration_minutes = CASE WHEN ?2 = 'completed' \
           THEN MAX(0, CAST(ROUND((julianday('now') - julianday(started_at)) * 1440) AS INTEGER)) \
           ELSE actual_duration_minutes END \
         WHERE id = ?1 AND status IN ({list})"
    );
    Ok(connection.execute(&sql, params![id, to, actor, reason])? == 1)
}

pub fn postpone(connection: &Connection, id: i64, date: &str, start: &str, actor: i64, reason: &str) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE surgeries SET status = 'postponed', scheduled_date = ?2, scheduled_start = ?3, \
           status_reason = ?5, status_changed_at = datetime('now'), status_changed_by = ?4, \
           postpone_count = postpone_count + 1, updated_at = datetime('now') \
         WHERE id = ?1 AND status IN ('scheduled','pre_op','postponed')",
        params![id, date, start, actor, reason],
    )? == 1)
}

pub fn save_notes(connection: &Connection, id: i64, notes: &OperativeNotesInput) -> Result<(), AppError> {
    connection.execute(
        "UPDATE surgeries SET intra_op_findings = ?2, procedure_performed = ?3, complications = ?4, \
           estimated_blood_loss_ml = ?5, post_op_plan = ?6, post_op_diet = ?7, post_op_mobility = ?8, \
           post_op_drains = ?9, post_op_follow_up = ?10, updated_at = datetime('now') WHERE id = ?1",
        params![
            id, notes.intra_op_findings, notes.procedure_performed, notes.complications,
            notes.estimated_blood_loss_ml, notes.post_op_plan, notes.post_op_diet, notes.post_op_mobility,
            notes.post_op_drains, notes.post_op_follow_up
        ],
    )?;
    Ok(())
}

pub fn sign(connection: &Connection, id: i64, user_id: i64) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE surgeries SET surgeon_signature_at = datetime('now'), surgeon_signature_by = ?2, \
         updated_at = datetime('now') WHERE id = ?1 AND surgeon_signature_at IS NULL AND status = 'completed'",
        params![id, user_id],
    )? == 1)
}

pub fn unsign(connection: &Connection, id: i64) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE surgeries SET surgeon_signature_at = NULL, surgeon_signature_by = NULL, \
         updated_at = datetime('now') WHERE id = ?1 AND surgeon_signature_at IS NOT NULL",
        params![id],
    )? == 1)
}

/// (ot, surgery, anesthesia) linked charge ids.
pub fn charge_ids(connection: &Connection, id: i64) -> Result<[Option<i64>; 3], AppError> {
    Ok(connection.query_row(
        "SELECT ot_charge_id, surgery_charge_id, anesthesia_charge_id FROM surgeries WHERE id = ?1",
        params![id],
        |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?]),
    )?)
}

/// `column` is one of the three fixed charge columns (never user input).
pub fn set_charge(connection: &Connection, id: i64, kind: ChargeKind, amount: i64, charge_id: Option<i64>) -> Result<(), AppError> {
    let (amount_col, id_col) = kind.columns();
    connection.execute(
        &format!("UPDATE surgeries SET {amount_col} = ?2, {id_col} = ?3, updated_at = datetime('now') WHERE id = ?1"),
        params![id, amount, charge_id],
    )?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargeKind {
    Ot,
    Surgery,
    Anesthesia,
}

impl ChargeKind {
    pub const ALL: [Self; 3] = [Self::Ot, Self::Surgery, Self::Anesthesia];

    fn columns(self) -> (&'static str, &'static str) {
        match self {
            Self::Ot => ("ot_charge_paise", "ot_charge_id"),
            Self::Surgery => ("surgery_charge_paise", "surgery_charge_id"),
            Self::Anesthesia => ("anesthesia_charge_paise", "anesthesia_charge_id"),
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            Self::Ot => "ot_charges",
            Self::Surgery => "surgery",
            Self::Anesthesia => "anesthesia",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ot => "OT charges",
            Self::Surgery => "Surgery",
            Self::Anesthesia => "Anesthesia",
        }
    }

    pub fn index(self) -> usize {
        match self {
            Self::Ot => 0,
            Self::Surgery => 1,
            Self::Anesthesia => 2,
        }
    }
}

pub fn exists_for_visit(connection: &Connection, visit_id: i64) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM surgeries WHERE visit_id = ?1)",
        params![visit_id],
        |row| row.get(0),
    )?)
}
