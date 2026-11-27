use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::ipd::{
    Admission, Bed, BedTransfer, CreateAdmission, CreateBed, CreateWard, UpdateBed, UpdateWard,
    Ward,
};

const WARD_COLUMNS: &str = "id, name, ward_type, floor, notes, active, created_at";

const BED_SELECT: &str =
    "SELECT b.id, b.ward_id, w.name, b.bed_number, b.status, b.daily_rate_paise, b.notes \
     FROM beds b JOIN wards w ON w.id = b.ward_id";

const ADMISSION_SELECT: &str =
    "SELECT a.id, a.patient_id, p.name, a.bed_id, b.bed_number, w.name, \
     a.doctor_id, d.name, a.visit_id, a.admitted_on, a.discharged_on, a.status, \
     a.daily_rate_paise, a.notes, a.created_at \
     FROM admissions a \
     JOIN patients p ON p.id = a.patient_id \
     JOIN beds b ON b.id = a.bed_id \
     JOIN wards w ON w.id = b.ward_id \
     LEFT JOIN doctors d ON d.id = a.doctor_id";

const TRANSFER_SELECT: &str = "SELECT t.id, t.admission_id, p.name, t.from_bed_id, f.bed_number, \
     t.to_bed_id, tb.bed_number, t.transferred_at, t.reason, t.performed_by \
     FROM bed_transfers t \
     JOIN admissions a ON a.id = t.admission_id \
     JOIN patients p ON p.id = a.patient_id \
     JOIN beds f ON f.id = t.from_bed_id \
     JOIN beds tb ON tb.id = t.to_bed_id";

fn map_ward(row: &Row<'_>) -> rusqlite::Result<Ward> {
    Ok(Ward {
        id: row.get(0)?,
        name: row.get(1)?,
        ward_type: row.get(2)?,
        floor: row.get(3)?,
        notes: row.get(4)?,
        active: row.get::<_, i64>(5)? != 0,
        created_at: row.get(6)?,
    })
}

fn map_bed(row: &Row<'_>) -> rusqlite::Result<Bed> {
    Ok(Bed {
        id: row.get(0)?,
        ward_id: row.get(1)?,
        ward_name: row.get(2)?,
        bed_number: row.get(3)?,
        status: row.get(4)?,
        daily_rate_paise: Some(row.get(5)?),
        notes: row.get(6)?,
    })
}

fn map_admission(row: &Row<'_>) -> rusqlite::Result<Admission> {
    Ok(Admission {
        id: row.get(0)?,
        patient_id: row.get(1)?,
        patient_name: row.get(2)?,
        bed_id: row.get(3)?,
        bed_number: row.get(4)?,
        ward_name: row.get(5)?,
        doctor_id: row.get(6)?,
        doctor_name: row.get(7)?,
        visit_id: row.get(8)?,
        admitted_on: row.get(9)?,
        discharged_on: row.get(10)?,
        status: row.get(11)?,
        daily_rate_paise: Some(row.get(12)?),
        notes: row.get(13)?,
        created_at: row.get(14)?,
    })
}

fn map_transfer(row: &Row<'_>) -> rusqlite::Result<BedTransfer> {
    Ok(BedTransfer {
        id: row.get(0)?,
        admission_id: row.get(1)?,
        patient_name: row.get(2)?,
        from_bed_id: row.get(3)?,
        from_bed_number: row.get(4)?,
        to_bed_id: row.get(5)?,
        to_bed_number: row.get(6)?,
        transferred_at: row.get(7)?,
        reason: row.get(8)?,
        performed_by: row.get(9)?,
    })
}

// Wards ---------------------------------------------------------------------

pub fn list_wards(connection: &Connection) -> Result<Vec<Ward>, AppError> {
    let sql = format!("SELECT {WARD_COLUMNS} FROM wards ORDER BY active DESC, name ASC");
    let mut statement = connection.prepare(&sql)?;
    let wards = statement.query_map([], map_ward)?;
    Ok(wards.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_ward(connection: &Connection, id: i64) -> Result<Option<Ward>, AppError> {
    let sql = format!("SELECT {WARD_COLUMNS} FROM wards WHERE id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_ward)
        .optional()?)
}

pub fn create_ward(connection: &Connection, input: &CreateWard) -> Result<Ward, AppError> {
    connection.execute(
        "INSERT INTO wards (name, ward_type, floor, notes) VALUES (?1, ?2, ?3, ?4)",
        params![input.name, input.ward_type, input.floor, input.notes],
    )?;
    find_ward(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created ward".into()))
}

pub fn update_ward(connection: &Connection, id: i64, input: &UpdateWard) -> Result<Ward, AppError> {
    connection.execute(
        "UPDATE wards SET name = ?2, ward_type = ?3, floor = ?4, notes = ?5, active = ?6 \
         WHERE id = ?1",
        params![
            id,
            input.name,
            input.ward_type,
            input.floor,
            input.notes,
            i64::from(input.active),
        ],
    )?;
    find_ward(connection, id)?.ok_or_else(|| AppError::NotFound(format!("ward {id}")))
}

// Beds ----------------------------------------------------------------------

pub fn list_beds(connection: &Connection) -> Result<Vec<Bed>, AppError> {
    let sql = format!("{BED_SELECT} ORDER BY w.name ASC, b.bed_number ASC");
    let mut statement = connection.prepare(&sql)?;
    let beds = statement.query_map([], map_bed)?;
    Ok(beds.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_bed(connection: &Connection, id: i64) -> Result<Option<Bed>, AppError> {
    let sql = format!("{BED_SELECT} WHERE b.id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_bed)
        .optional()?)
}

pub fn create_bed(connection: &Connection, input: &CreateBed) -> Result<Bed, AppError> {
    connection.execute(
        "INSERT INTO beds (ward_id, bed_number, daily_rate_paise, notes) \
         VALUES (?1, ?2, ?3, ?4)",
        params![
            input.ward_id,
            input.bed_number,
            input.daily_rate_paise,
            input.notes
        ],
    )?;
    find_bed(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created bed".into()))
}

pub fn update_bed(connection: &Connection, id: i64, input: &UpdateBed) -> Result<Bed, AppError> {
    connection.execute(
        "UPDATE beds SET ward_id = ?2, bed_number = ?3, status = ?4, \
         daily_rate_paise = ?5, notes = ?6 WHERE id = ?1",
        params![
            id,
            input.ward_id,
            input.bed_number,
            input.status,
            input.daily_rate_paise,
            input.notes
        ],
    )?;
    find_bed(connection, id)?.ok_or_else(|| AppError::NotFound(format!("bed {id}")))
}

pub fn set_bed_status(connection: &Connection, id: i64, status: &str) -> Result<(), AppError> {
    connection.execute(
        "UPDATE beds SET status = ?2 WHERE id = ?1",
        params![id, status],
    )?;
    Ok(())
}

pub fn bed_counts(connection: &Connection) -> Result<(i64, i64, i64), AppError> {
    let available: i64 = connection.query_row(
        "SELECT COUNT(*) FROM beds WHERE status = 'available'",
        [],
        |row| row.get(0),
    )?;
    let occupied: i64 = connection.query_row(
        "SELECT COUNT(*) FROM beds WHERE status = 'occupied'",
        [],
        |row| row.get(0),
    )?;
    let maintenance: i64 = connection.query_row(
        "SELECT COUNT(*) FROM beds WHERE status = 'maintenance'",
        [],
        |row| row.get(0),
    )?;
    Ok((available, occupied, maintenance))
}

// Admissions ----------------------------------------------------------------

pub fn list_admissions(connection: &Connection) -> Result<Vec<Admission>, AppError> {
    let sql = format!(
        "{ADMISSION_SELECT} ORDER BY CASE a.status WHEN 'admitted' THEN 0 ELSE 1 END, \
         a.admitted_on DESC"
    );
    let mut statement = connection.prepare(&sql)?;
    let admissions = statement.query_map([], map_admission)?;
    Ok(admissions.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_admission(connection: &Connection, id: i64) -> Result<Option<Admission>, AppError> {
    let sql = format!("{ADMISSION_SELECT} WHERE a.id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_admission)
        .optional()?)
}

pub fn active_for_patient(
    connection: &Connection,
    patient_id: i64,
) -> Result<Option<Admission>, AppError> {
    let sql = format!("{ADMISSION_SELECT} WHERE a.patient_id = ?1 AND a.status = 'admitted'");
    Ok(connection
        .query_row(&sql, params![patient_id], map_admission)
        .optional()?)
}

pub fn active_for_bed(connection: &Connection, bed_id: i64) -> Result<Option<Admission>, AppError> {
    let sql = format!("{ADMISSION_SELECT} WHERE a.bed_id = ?1 AND a.status = 'admitted'");
    Ok(connection
        .query_row(&sql, params![bed_id], map_admission)
        .optional()?)
}

/// Called inside the admission transaction. The rate is settled at admit time
/// so later bed-rate edits cannot change an existing stay's billing.
pub fn create_admission(
    connection: &Connection,
    patient_id: i64,
    input: &CreateAdmission,
    daily_rate_paise: i64,
) -> Result<Admission, AppError> {
    connection.execute(
        "INSERT INTO admissions \
         (patient_id, bed_id, doctor_id, visit_id, daily_rate_paise, notes) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            patient_id,
            input.bed_id,
            input.doctor_id,
            input.visit_id,
            daily_rate_paise,
            input.notes,
        ],
    )?;
    find_admission(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created admission".into()))
}

/// Returns false when the stay was closed by a concurrent discharge or transfer.
pub fn discharge(connection: &Connection, id: i64, notes: Option<&str>) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE admissions SET status = 'discharged', discharged_on = datetime('now'), \
         notes = COALESCE(?2, notes) WHERE id = ?1 AND status = 'admitted'",
        params![id, notes],
    )? == 1)
}

/// Returns false when the stay was closed by a concurrent discharge or transfer.
pub fn start_transfer(connection: &Connection, id: i64) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE admissions SET status = 'transferred', discharged_on = datetime('now') \
         WHERE id = ?1 AND status = 'admitted'",
        params![id],
    )? == 1)
}

pub fn reopen_transfer(
    connection: &Connection,
    previous: &Admission,
    to_bed_id: i64,
) -> Result<Admission, AppError> {
    connection.execute(
        "INSERT INTO admissions \
         (patient_id, bed_id, doctor_id, visit_id, admitted_on, status, daily_rate_paise, notes) \
         VALUES (?1, ?2, ?3, ?4, datetime('now'), 'admitted', ?5, ?6)",
        params![
            previous.patient_id,
            to_bed_id,
            previous.doctor_id,
            previous.visit_id,
            previous
                .daily_rate_paise
                .ok_or_else(|| AppError::InvariantViolated("admission rate missing".into()))?,
            previous.notes,
        ],
    )?;
    find_admission(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("transferred admission".into()))
}

pub fn record_transfer(
    connection: &Connection,
    admission_id: i64,
    from_bed_id: i64,
    to_bed_id: i64,
    reason: &str,
    performed_by: &str,
) -> Result<BedTransfer, AppError> {
    connection.execute(
        "INSERT INTO bed_transfers \
         (admission_id, from_bed_id, to_bed_id, reason, performed_by) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![admission_id, from_bed_id, to_bed_id, reason, performed_by,],
    )?;
    let id = connection.last_insert_rowid();
    let sql = format!("{TRANSFER_SELECT} WHERE t.id = ?1");
    connection
        .query_row(&sql, params![id], map_transfer)
        .map_err(Into::into)
}

pub fn list_transfers(connection: &Connection) -> Result<Vec<BedTransfer>, AppError> {
    let sql = format!("{TRANSFER_SELECT} ORDER BY t.transferred_at DESC, t.id DESC");
    let mut statement = connection.prepare(&sql)?;
    let transfers = statement.query_map([], map_transfer)?;
    Ok(transfers.collect::<Result<Vec<_>, _>>()?)
}

pub fn active_admission_count(connection: &Connection) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM admissions WHERE status = 'admitted'",
        [],
        |row| row.get(0),
    )?)
}

pub fn active_admissions_in_ward(connection: &Connection, ward_id: i64) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM admissions a JOIN beds b ON b.id = a.bed_id \
         WHERE b.ward_id = ?1 AND a.status = 'admitted'",
        params![ward_id],
        |row| row.get(0),
    )?)
}

pub fn set_visit_type(
    connection: &Connection,
    visit_id: i64,
    visit_type: &str,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE visits SET visit_type = ?2 WHERE id = ?1",
        params![visit_id, visit_type],
    )?;
    Ok(())
}
