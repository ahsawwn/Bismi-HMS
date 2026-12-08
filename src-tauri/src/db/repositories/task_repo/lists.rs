//! Task lists and the create dialog's pick lists.

use rusqlite::{params, params_from_iter, Connection};

use crate::errors::AppError;
use crate::models::task::{StaffGroup, StaffTask, TaskOption};

use super::{map, SELECT};

pub fn created_by(connection: &Connection, user_id: i64, limit: i64) -> Result<Vec<StaffTask>, AppError> {
    let mut statement =
        connection.prepare(&format!("{SELECT} WHERE t.created_by = ?1 ORDER BY t.id DESC LIMIT ?2"))?;
    let rows = statement.query_map(params![user_id, limit], map)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn assigned_to(connection: &Connection, user_id: i64) -> Result<Vec<StaffTask>, AppError> {
    let mut statement = connection.prepare(&format!(
        "{SELECT} WHERE t.assigned_to_user_id = ?1 AND t.status IN ('assigned', 'in_progress')
          ORDER BY (t.priority = 'urgent') DESC, t.id DESC"
    ))?;
    let rows = statement.query_map(params![user_id], map)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn all(
    connection: &Connection,
    status: Option<&str>,
    target_role: Option<&str>,
    limit: i64,
) -> Result<Vec<StaffTask>, AppError> {
    let mut statement = connection.prepare(&format!(
        "{SELECT} WHERE (?1 IS NULL OR t.status = ?1) AND (?2 IS NULL OR t.target_role = ?2)
          ORDER BY t.id DESC LIMIT ?3"
    ))?;
    let rows = statement.query_map(params![status, target_role, limit], map)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Who is asking for "open for me" (or accepting): id, role profile, admin flag.
pub struct Eligibility<'a> {
    pub user_id: i64,
    pub role: &'a str,
    pub is_admin: bool,
}

/// The single eligibility rule, as SQL (also used to check an accept):
/// direct target, my role, a role group of my role, a custom group I am in,
/// or a broadcast (never to admins). Expired-but-unswept rows are hidden.
pub const ELIGIBLE: &str = "t.status = 'open'
   AND (t.expires_at IS NULL OR t.expires_at > datetime('now'))
   AND t.created_by <> ?1
   AND (   (t.target_type = 'user' AND t.target_user_id = ?1)
        OR (t.target_type = 'role' AND t.target_role = ?2)
        OR (t.target_type = 'group' AND (
               EXISTS (SELECT 1 FROM staff_groups g2 WHERE g2.id = t.target_group_id
                         AND g2.group_type = 'role' AND g2.role = ?2)
            OR EXISTS (SELECT 1 FROM staff_group_members m WHERE m.group_id = t.target_group_id
                         AND m.user_id = ?1)))
        OR (t.target_type = 'broadcast' AND ?3 = 0))";

pub fn eligible_open(
    connection: &Connection,
    who: &Eligibility<'_>,
    task_id: Option<i64>,
) -> Result<Vec<StaffTask>, AppError> {
    let mut statement = connection.prepare(&format!(
        "{SELECT} WHERE {ELIGIBLE} AND (?4 IS NULL OR t.id = ?4)
          ORDER BY (t.priority = 'urgent') DESC, t.id DESC LIMIT 200"
    ))?;
    let rows = statement.query_map(
        params![who.user_id, who.role, who.is_admin as i64, task_id],
        map,
    )?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Role groups count the active users of the role; others count members.
pub fn groups(connection: &Connection) -> Result<Vec<StaffGroup>, AppError> {
    let mut statement = connection.prepare(
        "SELECT g.id, g.name, g.group_type, g.role,
                CASE WHEN g.group_type = 'role' THEN
                  (SELECT COUNT(*) FROM users u JOIN roles r ON r.code = u.role
                    WHERE u.active = 1 AND r.profile = g.role)
                ELSE (SELECT COUNT(*) FROM staff_group_members m WHERE m.group_id = g.id) END
           FROM staff_groups g ORDER BY g.name COLLATE NOCASE",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(StaffGroup {
            id: row.get(0)?,
            name: row.get(1)?,
            group_type: row.get(2)?,
            role: row.get(3)?,
            member_count: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn bed_options(connection: &Connection) -> Result<Vec<TaskOption>, AppError> {
    options(
        connection,
        "SELECT b.id, w.name || ' · Bed ' || b.bed_number FROM beds b JOIN wards w ON w.id = b.ward_id
          WHERE w.active = 1 ORDER BY w.name COLLATE NOCASE, b.bed_number",
    )
}

pub fn visit_options(connection: &Connection) -> Result<Vec<TaskOption>, AppError> {
    options(
        connection,
        "SELECT id, patient_name || ' · visit #' || id FROM visits
          WHERE status = 'open' AND created_at >= datetime('now', '-2 days')
          ORDER BY id DESC LIMIT 300",
    )
}

fn options(connection: &Connection, sql: &str) -> Result<Vec<TaskOption>, AppError> {
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map(params_from_iter(std::iter::empty::<i64>()), |row| {
        Ok(TaskOption { id: row.get(0)?, label: row.get(1)? })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
