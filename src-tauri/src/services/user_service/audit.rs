//! Account changes are security events: every create, edit, deactivation and
//! password reset lands in the audit log under the admin who made it.

use rusqlite::Connection;

use crate::db::repositories::user_repo;
use crate::errors::AppError;
use crate::models::user::User;
use crate::services::audit_service;

pub(super) fn record(
    connection: &Connection,
    actor_id: i64,
    event_type: &str,
    user: &User,
    summary: &str,
) -> Result<(), AppError> {
    let actor = user_repo::find_by_id(connection, actor_id)?.map(|actor| actor.username);
    audit_service::record_in(
        connection,
        event_type,
        "user",
        Some(&user.id.to_string()),
        &format!("{summary} {} ({})", user.username, user.role_code),
        actor.as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use crate::db;
    use crate::models::user::CreateUser;
    use crate::services::user_service;

    #[test]
    fn account_changes_are_audited_under_the_admin() {
        let path = std::env::temp_dir().join(format!(
            "bismi-user-audit-{}.db",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        db::run_migrations(&path).expect("migrations");
        let new_user = |username: &str, role: &str, actor: i64| {
            user_service::create(
                &path,
                actor,
                CreateUser {
                    username: username.into(),
                    full_name: "Test Person".into(),
                    password: "Accept!2026".into(),
                    role_code: role.into(),
                    staff_id: None,
                    doctor_id: None,
                },
            )
            .expect("user")
        };
        let admin = new_user("boss", "admin", 1);
        let clerk = new_user("clerk", "reception", admin.id);
        user_service::reset_password(&path, admin.id, clerk.id, "Changed!2026".into()).expect("reset");
        user_service::deactivate(&path, admin.id, clerk.id).expect("deactivate");

        let connection = db::open(&path).expect("open");
        let mut statement = connection
            .prepare("SELECT event_type, actor FROM audit_log WHERE entity = 'user' AND entity_id = ?1 ORDER BY id")
            .expect("query");
        let rows: Vec<(String, Option<String>)> = statement
            .query_map([clerk.id.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))
            .expect("rows")
            .collect::<Result<_, _>>()
            .expect("collect");
        let boss = Some("boss".to_string());
        assert_eq!(
            rows,
            vec![
                ("user.create".to_string(), boss.clone()),
                ("user.password_reset".to_string(), boss.clone()),
                ("user.deactivate".to_string(), boss),
            ]
        );
        drop(statement);
        drop(connection);
        std::fs::remove_file(path).ok();
    }
}
