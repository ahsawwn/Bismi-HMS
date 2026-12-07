//! Doctor accounts are linked to one `doctors` row and may only read the
//! visits, patients and clinical records attached to that doctor.
//! Every other role passes straight through these checks.

use std::collections::HashSet;

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;
use crate::models::user::{Role, SessionUser};

/// `Some(doctor_id)` when the actor must be scoped, `Some(-1)` for a doctor
/// account with no link (sees nothing), `None` for unscoped roles.
pub fn scope(actor: &SessionUser) -> Option<i64> {
    match actor.role {
        Role::Doctor => Some(actor.doctor_id.unwrap_or(-1)),
        _ => None,
    }
}

/// `scope` for reading a patient's record (lookup, history, notes,
/// prescriptions, labs, IVs). With `clinical.doctors_see_all_patients` on, a
/// linked doctor reads every patient; an unlinked one still sees nothing.
/// Writes keep using `scope` and `ensure_visit_access`.
pub fn read_scope(conn: &Connection, actor: &SessionUser) -> Result<Option<i64>, AppError> {
    match scope(actor) {
        Some(id)
            if id > 0 && crate::services::settings_service::doctors_see_all_patients(conn)? =>
        {
            Ok(None)
        }
        other => Ok(other),
    }
}

pub fn ensure_patient_read(
    conn: &Connection,
    actor: &SessionUser,
    patient_id: i64,
) -> Result<(), AppError> {
    match read_scope(conn, actor)? {
        None => Ok(()),
        Some(_) => ensure_patient_access(conn, actor, patient_id),
    }
}

pub fn ensure_visit_read(
    conn: &Connection,
    actor: &SessionUser,
    visit_id: i64,
) -> Result<(), AppError> {
    match read_scope(conn, actor)? {
        None => Ok(()),
        Some(_) => ensure_visit_access(conn, actor, visit_id),
    }
}

fn forbidden(what: &str) -> AppError {
    AppError::Domain {
        code: "FORBIDDEN",
        message: format!("This {what} belongs to another doctor"),
    }
}

pub fn ensure_visit_access(
    conn: &Connection,
    actor: &SessionUser,
    visit_id: i64,
) -> Result<(), AppError> {
    let Some(doctor_id) = scope(actor) else {
        return Ok(());
    };
    let owner: Option<Option<i64>> = conn
        .query_row(
            "SELECT doctor_id FROM visits WHERE id = ?1",
            params![visit_id],
            |r| r.get(0),
        )
        .optional()?;
    match owner {
        None => Err(AppError::NotFound(format!("visit {visit_id}"))),
        Some(Some(id)) if id == doctor_id => Ok(()),
        Some(_) => Err(forbidden("visit")),
    }
}

pub fn ensure_patient_access(
    conn: &Connection,
    actor: &SessionUser,
    patient_id: i64,
) -> Result<(), AppError> {
    let Some(doctor_id) = scope(actor) else {
        return Ok(());
    };
    if doctor_patient_ids(conn, doctor_id)?.contains(&patient_id) {
        Ok(())
    } else {
        Err(forbidden("patient"))
    }
}

/// Patients with at least one visit or admission under this doctor.
pub fn doctor_patient_ids(conn: &Connection, doctor_id: i64) -> Result<HashSet<i64>, AppError> {
    let mut statement = conn.prepare(
        "SELECT patient_id FROM visits WHERE doctor_id = ?1 AND patient_id IS NOT NULL
         UNION SELECT patient_id FROM admissions WHERE doctor_id = ?1 AND patient_id IS NOT NULL",
    )?;
    let rows = statement.query_map(params![doctor_id], |r| r.get::<_, i64>(0))?;
    Ok(rows.collect::<Result<HashSet<_>, _>>()?)
}

pub fn doctor_visit_ids(conn: &Connection, doctor_id: i64) -> Result<HashSet<i64>, AppError> {
    let mut statement = conn.prepare("SELECT id FROM visits WHERE doctor_id = ?1")?;
    let rows = statement.query_map(params![doctor_id], |r| r.get::<_, i64>(0))?;
    Ok(rows.collect::<Result<HashSet<_>, _>>()?)
}

/// Test helper: assigns a fresh doctor to `visit_id` and returns that doctor's linked account.
#[cfg(test)]
pub fn linked_doctor_for_visit(db_path: &std::path::Path, visit_id: i64) -> SessionUser {
    let doctor = crate::services::doctor_service::create(
        db_path,
        crate::models::doctor::CreateDoctor {
            name: "Dr. Scope".into(),
            specialty: None,
            default_fee_paise: 0,
            specialty_detail: None,
        },
    )
    .expect("doctor");
    crate::db::open(db_path)
        .expect("connection")
        .execute(
            "UPDATE visits SET doctor_id = ?1 WHERE id = ?2",
            params![doctor.id, visit_id],
        )
        .expect("assign doctor");
    SessionUser::test_as(99, "doc", "Doc", Role::Doctor, Some(doctor.id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor(role: Role, doctor_id: Option<i64>) -> SessionUser {
        SessionUser::test_as(1, "t", "T", role, doctor_id)
    }

    fn conn() -> Connection {
        let conn = Connection::open_in_memory().expect("db");
        conn.execute_batch(
            "CREATE TABLE visits (id INTEGER PRIMARY KEY, patient_id INTEGER, doctor_id INTEGER);
             CREATE TABLE admissions (id INTEGER PRIMARY KEY, patient_id INTEGER, doctor_id INTEGER);
             INSERT INTO visits VALUES (1, 10, 1), (2, 20, 2), (3, 30, NULL);
             INSERT INTO admissions VALUES (1, 40, 1);",
        )
        .expect("schema");
        conn
    }

    #[test]
    fn doctors_only_reach_their_own_visits_and_patients() {
        let conn = conn();
        let own = actor(Role::Doctor, Some(1));
        assert!(ensure_visit_access(&conn, &own, 1).is_ok());
        assert!(ensure_visit_access(&conn, &own, 2).is_err());
        assert!(ensure_visit_access(&conn, &own, 3).is_err());
        assert!(ensure_patient_access(&conn, &own, 10).is_ok());
        assert!(ensure_patient_access(&conn, &own, 40).is_ok());
        assert!(ensure_patient_access(&conn, &own, 20).is_err());
    }

    #[test]
    fn unlinked_doctors_see_nothing_and_other_roles_pass() {
        let conn = conn();
        assert!(ensure_visit_access(&conn, &actor(Role::Doctor, None), 1).is_err());
        assert!(ensure_visit_access(&conn, &actor(Role::Reception, None), 2).is_ok());
        assert!(ensure_patient_access(&conn, &actor(Role::Lab, None), 20).is_ok());
    }
}
