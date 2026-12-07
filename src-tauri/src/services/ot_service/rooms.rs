//! OT rooms (admin) and the OT nurse picker.

use std::path::Path;

use super::domain;
use crate::db::{self, repositories::ot_extra_repo};
use crate::errors::AppError;
use crate::models::ot::{OtNurse, OtRoom, OtRoomInput};
use crate::models::user::SessionUser;
use crate::services::audit_service;

const ROOM_TYPES: [&str; 3] = ["major", "minor", "procedure"];

fn validate(input: &OtRoomInput) -> Result<(), AppError> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return Err(AppError::Validation("Room name must be 1-60 characters".into()));
    }
    if !ROOM_TYPES.contains(&input.room_type.as_str()) {
        return Err(AppError::Validation("Room type must be major, minor or procedure".into()));
    }
    if input.notes.as_deref().is_some_and(|notes| notes.chars().count() > 500) {
        return Err(AppError::Validation("Notes may be up to 500 characters".into()));
    }
    Ok(())
}

pub fn list_rooms(db_path: &Path, include_inactive: bool) -> Result<Vec<OtRoom>, AppError> {
    ot_extra_repo::list_rooms(&db::open(db_path)?, include_inactive)
}

pub fn create_room(db_path: &Path, actor: &SessionUser, input: OtRoomInput) -> Result<OtRoom, AppError> {
    validate(&input)?;
    let mut connection = db::open(db_path)?;
    if ot_extra_repo::room_name_taken(&connection, &input.name, None)? {
        return Err(domain("ROOM_EXISTS", format!("An OT room named {} already exists", input.name.trim())));
    }
    let transaction = connection.transaction()?;
    let id = ot_extra_repo::insert_room(&transaction, &input)?;
    audit_service::record_in(&transaction, "ot.room.create", "ot_room", Some(&id.to_string()),
        &format!("OT room {} ({}) created", input.name.trim(), input.room_type), Some(&actor.username))?;
    transaction.commit()?;
    ot_extra_repo::find_room(&connection, id)?.ok_or_else(|| AppError::NotFound(format!("ot room {id}")))
}

/// Edits and (de)activation. A room with bookings is never deleted.
pub fn update_room(db_path: &Path, actor: &SessionUser, room_id: i64, input: OtRoomInput, active: bool) -> Result<OtRoom, AppError> {
    validate(&input)?;
    let mut connection = db::open(db_path)?;
    let room = ot_extra_repo::find_room(&connection, room_id)?.ok_or_else(|| AppError::NotFound(format!("ot room {room_id}")))?;
    if ot_extra_repo::room_name_taken(&connection, &input.name, Some(room_id))? {
        return Err(domain("ROOM_EXISTS", format!("An OT room named {} already exists", input.name.trim())));
    }
    let transaction = connection.transaction()?;
    ot_extra_repo::update_room(&transaction, room_id, &input, active)?;
    let change = match (room.active, active) {
        (true, false) => " (deactivated)",
        (false, true) => " (reactivated)",
        _ => "",
    };
    audit_service::record_in(&transaction, "ot.room.update", "ot_room", Some(&room_id.to_string()),
        &format!("OT room {} updated{change}", input.name.trim()), Some(&actor.username))?;
    transaction.commit()?;
    ot_extra_repo::find_room(&connection, room_id)?.ok_or_else(|| AppError::NotFound(format!("ot room {room_id}")))
}

pub fn list_nurses(db_path: &Path) -> Result<Vec<OtNurse>, AppError> {
    ot_extra_repo::ot_nurses(&db::open(db_path)?)
}
