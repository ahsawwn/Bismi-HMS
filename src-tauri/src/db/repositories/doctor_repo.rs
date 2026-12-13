use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::doctor::{AvailableDoctor, CreateDoctor, Doctor, UpdateDoctor};

const COLUMNS: &str =
    "id, name, specialty, default_fee_paise, active, on_duty, created_at, pmdc_number, specialty_detail, home_visit_enabled, off_duty_reason, off_duty_since";

fn map_row(row: &Row<'_>) -> rusqlite::Result<Doctor> {
    Ok(Doctor {
        id: row.get(0)?,
        name: row.get(1)?,
        specialty: row.get(2)?,
        default_fee_paise: row.get(3)?,
        active: row.get::<_, i64>(4)? != 0,
        on_duty: row.get::<_, i64>(5)? != 0,
        created_at: row.get(6)?,
        pmdc_number: row.get(7)?,
        specialty_detail: row.get(8)?,
        home_visit_enabled: row.get::<_, i64>(9)? != 0,
        off_duty_reason: row.get(10)?,
        off_duty_since: row.get(11)?,
    })
}

pub fn list(connection: &Connection) -> Result<Vec<Doctor>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM doctors ORDER BY active DESC, on_duty DESC, name ASC");
    let mut statement = connection.prepare(&sql)?;
    let doctors = statement.query_map([], map_row)?;
    Ok(doctors.collect::<Result<Vec<_>, _>>()?)
}

/// Only active doctors who explicitly toggled themselves on duty are assignable.
pub fn list_on_duty(connection: &Connection) -> Result<Vec<Doctor>, AppError> {
    let sql =
        format!("SELECT {COLUMNS} FROM doctors WHERE active = 1 AND on_duty = 1 ORDER BY name ASC");
    let mut statement = connection.prepare(&sql)?;
    let doctors = statement.query_map([], map_row)?;
    Ok(doctors.collect::<Result<Vec<_>, _>>()?)
}

/// Every active doctor for the desk's picker, with a status badge. Off-duty
/// doctors stay selectable: the badge only informs reception.
pub fn list_available_doctors(connection: &Connection) -> Result<Vec<AvailableDoctor>, AppError> {
    // Checked in today (attendance business date, host local) and not checked
    // out; a home visit that has started and not ended wins over both.
    let sql = "SELECT d.id, d.name, d.specialty, d.default_fee_paise, d.on_duty, d.home_visit_enabled,
         EXISTS(SELECT 1 FROM users u JOIN attendance a ON a.user_id = u.id
                WHERE u.doctor_id = d.id AND a.check_out_at IS NULL
                  AND a.business_date = date('now', 'localtime')),
         EXISTS(SELECT 1 FROM visits v WHERE v.doctor_id = d.id AND v.visit_type = 'home_visit'
                AND v.home_visit_started_at IS NOT NULL AND v.home_visit_ended_at IS NULL),
         d.off_duty_reason
         FROM doctors d WHERE d.active = 1 ORDER BY d.name";
    let mut statement = connection.prepare(sql)?;
    let doctors = statement.query_map([], |row| {
        let on_duty = row.get::<_, i64>(4)? != 0;
        let checked_in = row.get::<_, i64>(6)? != 0;
        let on_home_visit = row.get::<_, i64>(7)? != 0;
        let off_duty_reason: Option<String> = row.get(8)?;
        let available_now = (on_duty || checked_in) && !on_home_visit;
        let status = if on_home_visit {
            "On home visit".to_string()
        } else if available_now {
            "On duty".to_string()
        } else if checked_in {
            match &off_duty_reason {
                Some(reason) => format!("Off duty · {reason}"),
                None => "Off duty".to_string(),
            }
        } else {
            "Not checked in".to_string()
        };
        Ok(AvailableDoctor {
            id: row.get(0)?,
            name: row.get(1)?,
            specialty: row.get(2)?,
            default_fee_paise: row.get(3)?,
            active: true,
            on_duty,
            home_visit_enabled: row.get::<_, i64>(5)? != 0,
            available_now,
            status_note: Some(status),
        })
    })?;
    Ok(doctors.collect::<Result<Vec<_>, _>>()?)
}

pub fn checked_in_today(connection: &Connection, doctor_id: i64) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM users u JOIN attendance a ON a.user_id = u.id
          WHERE u.doctor_id = ?1 AND a.check_out_at IS NULL
            AND a.business_date = date('now', 'localtime'))",
        params![doctor_id],
        |row| row.get::<_, i64>(0),
    )? != 0)
}

pub fn set_duty(
    connection: &Connection,
    id: i64,
    on_duty: bool,
    reason: Option<&str>,
) -> Result<Doctor, AppError> {
    if on_duty {
        connection.execute(
            "UPDATE doctors SET on_duty = 1, off_duty_reason = NULL, off_duty_since = NULL WHERE id = ?1",
            params![id],
        )?;
    } else {
        connection.execute(
            "UPDATE doctors SET on_duty = 0, off_duty_reason = ?2, off_duty_since = datetime('now') WHERE id = ?1",
            params![id, reason],
        )?;
    }
    connection.execute(
        "INSERT INTO duty_status_log (doctor_id, status, reason) VALUES (?1, ?2, ?3)",
        params![id, if on_duty { "on_duty" } else { "off_duty" }, reason],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("doctor {id}")))
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<Doctor>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM doctors WHERE id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_row)
        .optional()?)
}

pub fn create(connection: &Connection, input: &CreateDoctor) -> Result<Doctor, AppError> {
    connection.execute(
        "INSERT INTO doctors (name, specialty, default_fee_paise, specialty_detail) VALUES (?1, ?2, ?3, ?4)",
        params![input.name, input.specialty, input.default_fee_paise, input.specialty_detail],
    )?;
    find_by_id(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created doctor".into()))
}

pub fn update(connection: &Connection, id: i64, input: &UpdateDoctor) -> Result<Doctor, AppError> {
    connection.execute(
        "UPDATE doctors SET name = ?2, specialty = ?3, default_fee_paise = ?4, active = ?5,
         pmdc_number = ?6, specialty_detail = ?7 WHERE id = ?1",
        params![
            id,
            input.name,
            input.specialty,
            input.default_fee_paise,
            i64::from(input.active),
            input.pmdc_number,
            input.specialty_detail,
        ],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("doctor {id}")))
}

pub fn deactivate(connection: &Connection, id: i64) -> Result<Doctor, AppError> {
    connection.execute(
        "UPDATE doctors SET active = 0, on_duty = 0 WHERE id = ?1",
        params![id],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("doctor {id}")))
}