use rusqlite::{params, Connection};

use crate::errors::AppError;
use crate::models::iv::{CreateIvRecording, IvAdditive, IvFluid, IvNote, IvRecording, IvRecordingAdditive, WardIvOrder};

const SELECT: &str = "SELECT i.id, i.visit_id, v.patient_id, v.patient_name,
        i.doctor_id, d.name, i.medicine_name, i.dosage, i.frequency, i.reason,
        (SELECT a.id FROM admissions a
          WHERE a.visit_id = i.visit_id AND a.discharged_on IS NULL
          ORDER BY a.id DESC LIMIT 1),
        i.created_by, i.created_at, i.status, i.status_updated_at, i.status_updated_by,
        i.fluid_id, i.volume_ml, i.rate_ml_hr, i.started_at, i.paused_at, i.pause_reason,
        i.completed_at
     FROM iv_recordings i
     JOIN visits v ON v.id = i.visit_id
     JOIN doctors d ON d.id = i.doctor_id";

fn map_base(row: &rusqlite::Row<'_>) -> rusqlite::Result<IvRecording> {
    Ok(IvRecording {
        id: row.get(0)?,
        visit_id: row.get(1)?,
        patient_id: row.get(2)?,
        patient_name: row.get(3)?,
        doctor_id: row.get(4)?,
        doctor_name: row.get(5)?,
        medicine_name: row.get(6)?,
        dosage: row.get(7)?,
        frequency: row.get(8)?,
        reason: row.get(9)?,
        admission_id: row.get(10)?,
        created_by: row.get(11)?,
        created_at: row.get(12)?,
        status: row.get(13)?,
        status_updated_at: row.get(14)?,
        status_updated_by: row.get(15)?,
        fluid_id: row.get(16)?,
        volume_ml: row.get(17)?,
        rate_ml_hr: row.get(18)?,
        started_at: row.get(19)?,
        paused_at: row.get(20)?,
        pause_reason: row.get(21)?,
        completed_at: row.get(22)?,
        additives: Vec::new(),
    })
}

/// Fills in `additives` for a list of orders with one extra query.
fn with_additives(
    connection: &Connection,
    mut orders: Vec<IvRecording>,
) -> Result<Vec<IvRecording>, AppError> {
    if orders.is_empty() {
        return Ok(orders);
    }
    for order in &mut orders {
        order.additives = additives_of(connection, order.id)?;
    }
    Ok(orders)
}

pub fn additives_of(connection: &Connection, iv_recording_id: i64) -> Result<Vec<IvRecordingAdditive>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, additive_id, name, dose FROM iv_recording_additives
          WHERE iv_recording_id = ?1 ORDER BY id",
    )?;
    let rows = statement.query_map(params![iv_recording_id], |row| {
        Ok(IvRecordingAdditive {
            id: row.get(0)?,
            additive_id: row.get(1)?,
            name: row.get(2)?,
            dose: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn create(
    connection: &Connection,
    input: &CreateIvRecording,
    doctor_id: i64,
    actor: &str,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO iv_recordings
           (visit_id, doctor_id, medicine_name, dosage, frequency, reason, created_by,
            fluid_id, volume_ml, rate_ml_hr)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            input.visit_id,
            doctor_id,
            input.medicine_name.trim(),
            input.dosage.as_deref(),
            input.frequency.as_deref(),
            input.reason.as_deref(),
            actor,
            input.fluid_id,
            input.volume_ml,
            input.rate_ml_hr,
        ],
    )?;
    let id = connection.last_insert_rowid();
    for additive in &input.additives {
        connection.execute(
            "INSERT INTO iv_recording_additives (iv_recording_id, additive_id, name, dose)
             VALUES (?1, ?2, ?3, ?4)",
            params![id, additive.additive_id, additive.name.trim(), additive.dose.as_deref()],
        )?;
    }
    Ok(id)
}

pub fn find_by_visit(connection: &Connection, visit_id: i64) -> Result<Vec<IvRecording>, AppError> {
    let mut statement = connection.prepare(&format!("{SELECT} WHERE i.visit_id = ?1 ORDER BY i.id"))?;
    let rows = statement.query_map(params![visit_id], map_base)?;
    with_additives(connection, rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<IvRecording>, AppError> {
    use rusqlite::OptionalExtension;
    let Some(order) = connection
        .query_row(&format!("{SELECT} WHERE i.id = ?1"), params![id], map_base)
        .optional()?
    else {
        return Ok(None);
    };
    let mut order = order;
    order.additives = additives_of(connection, order.id)?;
    Ok(Some(order))
}

/// Compare-and-set so two phones cannot both move the same order. Stamps
/// `started_at`/`completed_at` on the matching transition.
pub fn set_status(
    connection: &Connection,
    id: i64,
    from: &str,
    to: &str,
    actor: &str,
) -> Result<bool, AppError> {
    let stamp_column = match to {
        "running" => Some("started_at"),
        "completed" => Some("completed_at"),
        _ => None,
    };
    let sql = match stamp_column {
        Some(column) => format!(
            "UPDATE iv_recordings
                SET status = ?3, status_updated_at = datetime('now'), status_updated_by = ?4,
                    {column} = datetime('now')
              WHERE id = ?1 AND status = ?2"
        ),
        None => "UPDATE iv_recordings
                    SET status = ?3, status_updated_at = datetime('now'), status_updated_by = ?4
                  WHERE id = ?1 AND status = ?2"
            .to_string(),
    };
    Ok(connection.execute(&sql, params![id, from, to, actor])? == 1)
}

/// Pause is a note on a running IV, not a status change, so it stays
/// resumable and never looks like `completed`/`cancelled` to a reader.
pub fn pause(connection: &Connection, id: i64, reason: Option<&str>, actor: &str) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE iv_recordings
            SET paused_at = datetime('now'), pause_reason = ?2,
                status_updated_at = datetime('now'), status_updated_by = ?3
          WHERE id = ?1 AND status = 'running' AND paused_at IS NULL",
        params![id, reason, actor],
    )? == 1)
}

pub fn resume(connection: &Connection, id: i64, actor: &str) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE iv_recordings
            SET paused_at = NULL, pause_reason = NULL,
                status_updated_at = datetime('now'), status_updated_by = ?2
          WHERE id = ?1 AND status = 'running' AND paused_at IS NOT NULL",
        params![id, actor],
    )? == 1)
}

pub fn find_by_patient(connection: &Connection, patient_id: i64) -> Result<Vec<IvRecording>, AppError> {
    let mut statement =
        connection.prepare(&format!("{SELECT} WHERE v.patient_id = ?1 ORDER BY i.id DESC"))?;
    let rows = statement.query_map(params![patient_id], map_base)?;
    with_additives(connection, rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn list_pending(connection: &Connection) -> Result<Vec<IvRecording>, AppError> {
    let mut statement = connection.prepare(&format!(
        "{SELECT} WHERE i.requires_ipd = 1 AND v.status != 'cancelled'
          AND (SELECT a.id FROM admissions a
                WHERE a.visit_id = i.visit_id AND a.discharged_on IS NULL
                LIMIT 1) IS NULL
         ORDER BY i.created_at, i.id"
    ))?;
    let rows = statement.query_map([], map_base)?;
    with_additives(connection, rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Active (ordered or running) IV orders on every current admission in a
/// ward, for the nurse's ward-wide IV tab.
pub fn find_active_by_ward(connection: &Connection, ward_id: i64) -> Result<Vec<WardIvOrder>, AppError> {
    let mut statement = connection.prepare(
        "SELECT i.id, i.visit_id, v.patient_id, v.patient_name,
                i.doctor_id, d.name, i.medicine_name, i.dosage, i.frequency, i.reason,
                a.id, i.created_by, i.created_at, i.status, i.status_updated_at, i.status_updated_by,
                i.fluid_id, i.volume_ml, i.rate_ml_hr, i.started_at, i.paused_at, i.pause_reason,
                i.completed_at, w.id, w.name, b.bed_number
           FROM iv_recordings i
           JOIN visits v ON v.id = i.visit_id
           JOIN doctors d ON d.id = i.doctor_id
           JOIN admissions a ON a.visit_id = i.visit_id AND a.discharged_on IS NULL
           JOIN beds b ON b.id = a.bed_id
           JOIN wards w ON w.id = b.ward_id
          WHERE w.id = ?1 AND i.status IN ('ordered', 'running')
          ORDER BY i.id",
    )?;
    let rows = statement.query_map(params![ward_id], |row| {
        Ok((map_base(row)?, row.get::<_, i64>(23)?, row.get::<_, String>(24)?, row.get::<_, String>(25)?))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (mut order, ward_id, ward_name, bed_label) = row?;
        order.additives = additives_of(connection, order.id)?;
        out.push(WardIvOrder { order, ward_id, ward_name, bed_label });
    }
    Ok(out)
}

/// Active IV orders across every patient the doctor is seeing, for the
/// doctor's mobile "IVs running" card. Read-only, no ward scoping needed.
pub fn find_active_by_doctor(connection: &Connection, doctor_id: i64) -> Result<Vec<WardIvOrder>, AppError> {
    let mut statement = connection.prepare(
        "SELECT i.id, i.visit_id, v.patient_id, v.patient_name,
                i.doctor_id, d.name, i.medicine_name, i.dosage, i.frequency, i.reason,
                a.id, i.created_by, i.created_at, i.status, i.status_updated_at, i.status_updated_by,
                i.fluid_id, i.volume_ml, i.rate_ml_hr, i.started_at, i.paused_at, i.pause_reason,
                i.completed_at, w.id, w.name, b.bed_number
           FROM iv_recordings i
           JOIN visits v ON v.id = i.visit_id
           JOIN doctors d ON d.id = i.doctor_id
           JOIN admissions a ON a.visit_id = i.visit_id AND a.discharged_on IS NULL
           JOIN beds b ON b.id = a.bed_id
           JOIN wards w ON w.id = b.ward_id
          WHERE i.doctor_id = ?1 AND i.status IN ('ordered', 'running')
          ORDER BY i.id",
    )?;
    let rows = statement.query_map(params![doctor_id], |row| {
        Ok((map_base(row)?, row.get::<_, i64>(23)?, row.get::<_, String>(24)?, row.get::<_, String>(25)?))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (mut order, ward_id, ward_name, bed_label) = row?;
        order.additives = additives_of(connection, order.id)?;
        out.push(WardIvOrder { order, ward_id, ward_name, bed_label });
    }
    Ok(out)
}

pub fn add_note(
    connection: &Connection,
    iv_recording_id: i64,
    note: &str,
    created_by: i64,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO iv_notes (iv_recording_id, note, created_by) VALUES (?1, ?2, ?3)",
        params![iv_recording_id, note, created_by],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn find_notes(connection: &Connection, iv_recording_id: i64) -> Result<Vec<IvNote>, AppError> {
    let mut statement = connection.prepare(
        "SELECT n.id, n.iv_recording_id, n.note, n.created_at, COALESCE(u.display_name, 'Unknown')
           FROM iv_notes n LEFT JOIN users u ON u.id = n.created_by
          WHERE n.iv_recording_id = ?1 ORDER BY n.id",
    )?;
    let rows = statement.query_map(params![iv_recording_id], |row| {
        Ok(IvNote {
            id: row.get(0)?,
            iv_recording_id: row.get(1)?,
            note: row.get(2)?,
            created_at: row.get(3)?,
            created_by_name: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// The visit's IV slip code, if a slip was ever printed.
pub fn slip_code(connection: &Connection, visit_id: i64) -> Result<Option<String>, AppError> {
    Ok(connection.query_row(
        "SELECT slip_code FROM visits WHERE id = ?1",
        params![visit_id],
        |row| row.get(0),
    )?)
}

/// Sets the code only while none exists. Returns false when another code won
/// the race or the value is already taken by another visit.
pub fn claim_slip_code(
    connection: &Connection,
    visit_id: i64,
    code: &str,
) -> Result<bool, AppError> {
    match connection.execute(
        "UPDATE visits SET slip_code = ?2 WHERE id = ?1 AND slip_code IS NULL",
        params![visit_id, code],
    ) {
        Ok(changed) => Ok(changed == 1),
        Err(rusqlite::Error::SqliteFailure(error, _))
            if error.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            Ok(false)
        }
        Err(error) => Err(error.into()),
    }
}

fn parse_additive_ids(json: &str) -> Vec<i64> {
    serde_json::from_str(json).unwrap_or_default()
}

pub fn list_fluids(connection: &Connection, include_inactive: bool) -> Result<Vec<IvFluid>, AppError> {
    let sql = if include_inactive {
        "SELECT id, name, short_name, default_volume_ml, default_rate_ml_hr, price_paise,
                common_additive_ids, active FROM iv_fluids ORDER BY name"
    } else {
        "SELECT id, name, short_name, default_volume_ml, default_rate_ml_hr, price_paise,
                common_additive_ids, active FROM iv_fluids WHERE active = 1 ORDER BY name"
    };
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map([], |row| {
        let common_additive_ids: String = row.get(6)?;
        Ok(IvFluid {
            id: row.get(0)?,
            name: row.get(1)?,
            short_name: row.get(2)?,
            default_volume_ml: row.get(3)?,
            default_rate_ml_hr: row.get(4)?,
            price_paise: row.get(5)?,
            common_additive_ids: parse_additive_ids(&common_additive_ids),
            active: row.get::<_, i64>(7)? == 1,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn find_fluid(connection: &Connection, id: i64) -> Result<Option<IvFluid>, AppError> {
    use rusqlite::OptionalExtension;
    Ok(connection
        .query_row(
            "SELECT id, name, short_name, default_volume_ml, default_rate_ml_hr, price_paise,
                    common_additive_ids, active FROM iv_fluids WHERE id = ?1",
            params![id],
            |row| {
                let common_additive_ids: String = row.get(6)?;
                Ok(IvFluid {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    short_name: row.get(2)?,
                    default_volume_ml: row.get(3)?,
                    default_rate_ml_hr: row.get(4)?,
                    price_paise: row.get(5)?,
                    common_additive_ids: parse_additive_ids(&common_additive_ids),
                    active: row.get::<_, i64>(7)? == 1,
                })
            },
        )
        .optional()?)
}

pub fn list_additives(connection: &Connection, include_inactive: bool) -> Result<Vec<IvAdditive>, AppError> {
    let sql = if include_inactive {
        "SELECT id, name, short_name, default_dose, price_paise, active FROM iv_additives ORDER BY name"
    } else {
        "SELECT id, name, short_name, default_dose, price_paise, active FROM iv_additives
          WHERE active = 1 ORDER BY name"
    };
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map([], |row| {
        Ok(IvAdditive {
            id: row.get(0)?,
            name: row.get(1)?,
            short_name: row.get(2)?,
            default_dose: row.get(3)?,
            price_paise: row.get(4)?,
            active: row.get::<_, i64>(5)? == 1,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn find_additives_by_ids(connection: &Connection, ids: &[i64]) -> Result<Vec<IvAdditive>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let sql = format!(
        "SELECT id, name, short_name, default_dose, price_paise, active FROM iv_additives
          WHERE id IN ({placeholders})"
    );
    let mut statement = connection.prepare(&sql)?;
    let params = rusqlite::params_from_iter(ids.iter());
    let rows = statement.query_map(params, |row| {
        Ok(IvAdditive {
            id: row.get(0)?,
            name: row.get(1)?,
            short_name: row.get(2)?,
            default_dose: row.get(3)?,
            price_paise: row.get(4)?,
            active: row.get::<_, i64>(5)? == 1,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}
