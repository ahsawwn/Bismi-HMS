//! One-click "Bismi Complex Hospital defaults": the hospital's doctors, wards,
//! beds, staff and their logins, for a fresh install only. Refuses to run once
//! any doctor, ward, staff member or second user exists, so it never touches
//! real data. The admin is never created here (the setup wizard does that).

mod data;
mod status;
#[cfg(test)]
mod tests;

use std::path::Path;

use rusqlite::{params, Connection, TransactionBehavior};
use serde::Serialize;

use crate::db;
use crate::errors::AppError;
use crate::services::{audit_service, auth_service};

pub use data::DEFAULT_PASSWORD;

pub use status::{is_already_seeded, status, SeedStatus};
use status::{refusal, LOADED_KEY};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffCredential {
    pub username: String,
    pub display_name: String,
    pub role: String,
    pub default_password: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WardSummary {
    pub id: i64,
    pub name: String,
    pub bed_count: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedSummary {
    pub admin_username: String,
    pub staff_created: Vec<StaffCredential>,
    pub doctors_created: Vec<StaffCredential>,
    pub wards_created: Vec<WardSummary>,
    pub total_beds: usize,
}

pub fn seed_bismi_defaults(db_path: &Path, admin_username: &str) -> Result<SeedSummary, AppError> {
    let mut connection = db::open(db_path)?;
    // Immediate: the emptiness check and the inserts hold one write lock.
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(message) = refusal(&tx)? {
        return Err(AppError::Domain { code: "SEED_REFUSED", message });
    }

    let mut doctors_created = Vec::new();
    for doctor in &data::DOCTORS {
        tx.execute(
            "INSERT INTO doctors (name, specialty, default_fee_paise, active) VALUES (?1, ?2, ?3, 1)",
            params![doctor.name, doctor.specialty, doctor.fee_paise],
        )?;
        let doctor_id = tx.last_insert_rowid();
        doctors_created.push(insert_login(&tx, doctor.username, doctor.name, "doctor", None, Some(doctor_id))?);
    }

    let mut wards_created = Vec::new();
    for ward in &data::WARDS {
        tx.execute(
            "INSERT INTO wards (name, ward_type, floor, active) VALUES (?1, ?2, ?3, 1)",
            params![ward.name, ward.ward_type, ward.floor],
        )?;
        let ward_id = tx.last_insert_rowid();
        for number in 1..=ward.beds {
            tx.execute(
                "INSERT INTO beds (ward_id, bed_number, status, daily_rate_paise) \
                 VALUES (?1, ?2, 'available', ?3)",
                params![ward_id, format!("{}-{number:02}", ward.bed_prefix), ward.daily_rate_paise],
            )?;
        }
        wards_created.push(WardSummary { id: ward_id, name: ward.name.into(), bed_count: ward.beds });
    }
    let total_beds = wards_created.iter().map(|ward| ward.bed_count).sum();

    let first_ward = wards_created[0].id;
    let mut staff_created = Vec::new();
    for person in &data::STAFF {
        // Salary 0 and phone NULL on purpose: the admin fills them in.
        tx.execute(
            "INSERT INTO staff (name, role, assigned_ward_id, monthly_salary_paise, active, notes) \
             VALUES (?1, ?2, ?3, 0, 1, ?4)",
            params![person.name, person.staff_role, person.on_first_ward.then_some(first_ward), person.notes],
        )?;
        let staff_id = tx.last_insert_rowid();
        staff_created.push(insert_login(&tx, person.username, person.name, person.user_role, Some(staff_id), None)?);
    }

    tx.execute(
        "INSERT INTO settings (key, value, updated_at) VALUES (?1, 'true', datetime('now')) \
         ON CONFLICT(key) DO UPDATE SET value = 'true', updated_at = datetime('now')",
        [LOADED_KEY],
    )?;
    let summary = format!(
        "Bismi Complex Hospital defaults loaded ({} users, {} doctors, {} wards, {total_beds} beds)",
        staff_created.len() + doctors_created.len(),
        doctors_created.len(),
        wards_created.len(),
    );
    audit_service::record_in(&tx, "seed.loaded", "system", Some("bismi_defaults"), &summary, Some(admin_username))?;
    tx.commit()?;

    Ok(SeedSummary {
        admin_username: admin_username.into(),
        staff_created,
        doctors_created,
        wards_created,
        total_beds,
    })
}

/// One login per person, each with its own argon2 salt, forced to change
/// the default password at first sign-in.
fn insert_login(
    tx: &Connection,
    username: &str,
    display_name: &str,
    role: &str,
    staff_id: Option<i64>,
    doctor_id: Option<i64>,
) -> Result<StaffCredential, AppError> {
    let hash = auth_service::hash_password(DEFAULT_PASSWORD)?;
    tx.execute(
        "INSERT INTO users (username, password_hash, role, display_name, staff_id, doctor_id, active, must_change_password) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 1)",
        params![username, hash, role, display_name, staff_id, doctor_id],
    )?;
    Ok(StaffCredential {
        username: username.into(),
        display_name: display_name.into(),
        role: role.into(),
        default_password: DEFAULT_PASSWORD.into(),
    })
}
