use std::net::IpAddr;
use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::{Duration, NaiveDateTime, Utc};
use uuid::Uuid;

use crate::db::{self, repositories::session_repo, repositories::user_repo, AppState};
use crate::errors::AppError;
use crate::models::role::Capability;
use crate::models::session::{LoginResponse, Session, SessionRecord};
use crate::models::user::{SessionUser, User};
use crate::services::lan_guard;

const INACTIVITY_HOURS: i64 = 12;
const MAX_LIFETIME_DAYS: i64 = 7;
const STAMP: &str = "%Y-%m-%d %H:%M:%S";

type SessionSlot = Arc<Mutex<Option<Session>>>;

fn stamp() -> String {
    Utc::now().naive_utc().format(STAMP).to_string()
}

fn parse(value: &str) -> Result<NaiveDateTime, AppError> {
    NaiveDateTime::parse_from_str(value, STAMP).map_err(|_| AppError::Domain {
        code: "SESSION_EXPIRED",
        message: "This session is no longer valid".into(),
    })
}

pub fn session_from(user: User) -> SessionUser {
    SessionUser {
        id: user.id,
        username: user.username,
        full_name: user.full_name,
        role: user.role,
        role_code: user.role_code,
        role_label: user.role_label,
        permissions: user.permissions,
        staff_id: user.staff_id,
        doctor_id: user.doctor_id,
    }
}

fn expired() -> AppError {
    AppError::Domain {
        code: "SESSION_EXPIRED",
        message: "Your session expired. Please sign in again.".into(),
    }
}

fn unauthorized() -> AppError {
    AppError::Domain {
        code: "UNAUTHORIZED",
        message: "Please sign in to continue".into(),
    }
}

fn lock_slot(slot: &SessionSlot) -> Result<std::sync::MutexGuard<'_, Option<Session>>, AppError> {
    slot.lock().map_err(|_| AppError::Domain {
        code: "SESSION_ERROR",
        message: "Session state is unavailable".into(),
    })
}

/// Creates a 12-hour session, hard-capped at 7 days, and returns the token that
/// Tauri stores in tauri-plugin-store or the browser stores in localStorage.
pub fn issue(
    db_path: &Path,
    user: &SessionUser,
    client_ip: IpAddr,
) -> Result<LoginResponse, AppError> {
    let connection = db::open(db_path)?;
    session_repo::delete_expired(&connection, &stamp())?;
    let now = stamp();
    let created_at = parse(&now)?;
    let expires_at = (created_at + Duration::hours(INACTIVITY_HOURS))
        .format(STAMP)
        .to_string();
    let record = SessionRecord {
        token: Uuid::new_v4().to_string(),
        user_id: user.id,
        created_at: now.clone(),
        expires_at,
        last_seen_at: now,
    };
    session_repo::create(&connection, &record)?;
    session_repo::set_client_ip(&connection, &record.token, &client_ip.to_string())?;
    Ok(LoginResponse {
        user: user.clone(),
        token: record.token,
    })
}

/// Validates, refreshes and returns the current user. Called on every
/// authenticated Tauri command and HTTP request so a stale role or deactivated
/// account cannot keep access.
pub fn authenticate(
    db_path: &Path,
    slot: &SessionSlot,
    allowed: &[Capability],
) -> Result<SessionUser, AppError> {
    let token = {
        let guard = lock_slot(slot)?;
        guard.as_ref().map(|session| session.token.clone())
    };
    let Some(token) = token else {
        return Err(unauthorized());
    };
    let (user, refreshed) = validate_token(db_path, &token, Some(allowed))?;
    let mut guard = lock_slot(slot)?;
    *guard = Some(refreshed);
    Ok(user)
}

/// Same as authenticate but for the public auth-status command: an expired or
/// missing session is reported as signed out rather than as an error.
pub fn current(db_path: &Path, slot: &SessionSlot) -> Result<Option<SessionUser>, AppError> {
    let token = {
        let guard = lock_slot(slot)?;
        guard.as_ref().map(|session| session.token.clone())
    };
    let Some(token) = token else {
        return Ok(None);
    };
    match validate_token(db_path, &token, None) {
        Ok((user, refreshed)) => {
            let mut guard = lock_slot(slot)?;
            *guard = Some(refreshed);
            Ok(Some(user))
        }
        Err(error) if error.code() == "SESSION_EXPIRED" || error.code() == "UNAUTHORIZED" => {
            let mut guard = lock_slot(slot)?;
            *guard = None;
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

/// Restores a persisted token at app/webview startup. Invalid tokens are
/// removed and leave the app on the login/setup screen.
pub fn restore(state: &AppState, token: &str) -> Result<Option<SessionUser>, AppError> {
    let (user, session) = match validate_token(&state.db_path, token, None) {
        Ok(value) => value,
        Err(error) if error.code() == "SESSION_EXPIRED" || error.code() == "UNAUTHORIZED" => {
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    let mut guard = lock_slot(&state.session)?;
    *guard = Some(session);
    Ok(Some(user))
}

/// HTTP requests carry their token in the Authorization header rather than in
/// the single Tauri-managed session slot, but use the same validation rules.
pub fn authorize(
    db_path: &Path,
    token: &str,
    allowed: &[Capability],
) -> Result<SessionUser, AppError> {
    validate_token(db_path, token, Some(allowed)).map(|(user, _)| user)
}

pub fn status_for_token(
    db_path: &Path,
    token: Option<&str>,
) -> Result<Option<SessionUser>, AppError> {
    let Some(token) = token else {
        return Ok(None);
    };
    match validate_token(db_path, token, None) {
        Ok((user, _)) => Ok(Some(user)),
        Err(error) if error.code() == "SESSION_EXPIRED" || error.code() == "UNAUTHORIZED" => {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

/// The address stored when the Tauri-held session was created. Desktop IPC
/// sessions are local, so this is loopback unless something odd happened.
pub fn client_ip(state: &AppState) -> Result<IpAddr, AppError> {
    let token = {
        let guard = lock_slot(&state.session)?;
        guard.as_ref().map(|session| session.token.clone())
    };
    let Some(token) = token else {
        return Err(unauthorized());
    };
    let stored = session_repo::client_ip(&db::open(&state.db_path)?, &token)?;
    Ok(lan_guard::parse_stored(stored.as_deref()))
}

pub fn revoke_token(db_path: &Path, token: &str) -> Result<(), AppError> {
    session_repo::delete(&db::open(db_path)?, token)
}

pub fn adopt(state: &AppState, token: &str) -> Result<(), AppError> {
    restore(state, token)?;
    Ok(())
}

pub fn invalidate_user(db_path: &Path, user_id: i64) -> Result<(), AppError> {
    session_repo::delete_for_user(&db::open(db_path)?, user_id)
}

pub fn clear(state: &AppState) -> Result<(), AppError> {
    let token = {
        let guard = lock_slot(&state.session)?;
        guard.as_ref().map(|session| session.token.clone())
    };
    if let Some(token) = token {
        session_repo::delete(&db::open(&state.db_path)?, &token)?;
    }
    let mut guard = lock_slot(&state.session)?;
    *guard = None;
    Ok(())
}

fn validate_token(
    db_path: &Path,
    token: &str,
    allowed: Option<&[Capability]>,
) -> Result<(SessionUser, Session), AppError> {
    let connection = db::open(db_path)?;
    let Some(record) = session_repo::find(&connection, token)? else {
        return Err(expired());
    };
    let now_text = stamp();
    let now = parse(&now_text)?;
    let created = parse(&record.created_at)?;
    let expires = parse(&record.expires_at)?;
    let hard_cap = created + Duration::days(MAX_LIFETIME_DAYS);
    if now >= expires || now >= hard_cap {
        session_repo::delete(&connection, token)?;
        return Err(expired());
    }

    let user =
        user_repo::find_by_id(&connection, record.user_id)?.ok_or_else(|| AppError::Domain {
            code: "ACCOUNT_INACTIVE",
            message: "This account no longer exists".into(),
        })?;
    if !user.active {
        session_repo::delete(&connection, token)?;
        return Err(AppError::Domain {
            code: "ACCOUNT_INACTIVE",
            message: "This account is inactive. Ask an administrator to reactivate it.".into(),
        });
    }
    if let Some(allowed) = allowed {
        let permitted = allowed.iter().any(|capability| {
            user.permissions.contains(capability) && Capability::allowed_for(user.role, *capability)
        });
        if !permitted {
            let (message, data) =
                Capability::forbidden_detail(&user.role_label, &user.permissions, allowed);
            return Err(AppError::with_data("FORBIDDEN", message, data));
        }
    }

    let next_expiry = std::cmp::min(now + Duration::hours(INACTIVITY_HOURS), hard_cap)
        .format(STAMP)
        .to_string();
    // LAN clients poll several screens at once. Refreshing the session row on
    // every call turns reads into writes and fights other devices for the DB
    // lock, so only persist a heartbeat once a minute.
    let last_seen = parse(&record.last_seen_at).unwrap_or(created);
    let (expires_at, last_seen_at) = if (now - last_seen).num_seconds() >= 60 {
        session_repo::touch(&connection, token, &now_text, &next_expiry)?;
        (next_expiry, now_text)
    } else {
        (record.expires_at, record.last_seen_at)
    };

    let session_user = session_from(user);
    let refreshed = Session {
        token: token.to_string(),
        user: session_user.clone(),
        created_at: record.created_at,
        expires_at,
        last_seen_at,
    };
    Ok((session_user, refreshed))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::models::role::{Capability, RoleProfile};

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-session-test-{nanos}.db"))
    }

    fn seeded_user() -> SessionUser {
        SessionUser {
            id: 1,
            username: "reception".into(),
            full_name: "Reception One".into(),
            role: RoleProfile::Reception,
            role_code: "reception".into(),
            role_label: "Reception".into(),
            permissions: Capability::ceiling(RoleProfile::Reception).to_vec(),
            staff_id: None,
            doctor_id: None,
        }
    }

    #[test]
    fn editable_permissions_cannot_exceed_the_safety_profile() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let connection = db::open(&path).expect("open");
        connection
            .execute_batch(
                "INSERT INTO roles (code, label, profile, sort_order) \
                 VALUES ('lab-finance', 'Lab Finance', 'lab', 9); \
                 INSERT INTO role_permissions (role_code, permission) VALUES \
                 ('lab-finance', 'authenticated'), ('lab-finance', 'finance'), \
                 ('lab-finance', 'lab'); \
                 INSERT INTO users (id, username, display_name, password_hash, role) \
                 VALUES (1, 'labfinance', 'Lab Finance', 'hash', 'lab-finance');",
            )
            .expect("custom role and user");
        drop(connection);

        let mut actor = seeded_user();
        actor.role = RoleProfile::Lab;
        actor.role_code = "lab-finance".into();
        actor.permissions = vec![
            Capability::Authenticated,
            Capability::Finance,
            Capability::Lab,
        ];
        let response = issue(&path, &actor, crate::services::lan_guard::loopback()).expect("issue");
        let slot: SessionSlot = Arc::new(Mutex::new(None));
        let fake_state = AppState {
            db_path: path.clone(),
            session: slot.clone(),
            events: crate::services::events::EventBus::new(),
        };
        restore(&fake_state, &response.token).expect("restore");

        let forbidden = authenticate(&path, &slot, &[Capability::Finance]);
        assert_eq!(forbidden.err().map(|error| error.code()), Some("FORBIDDEN"));
        let allowed = authenticate(&path, &slot, &[Capability::Lab]).expect("lab capability");
        assert_eq!(allowed.role_code, "lab-finance");
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn issued_session_refreshes_and_enforces_roles() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let connection = db::open(&path).expect("open");
        connection
            .execute(
                "INSERT INTO users (id, username, display_name, password_hash, role) \
                 VALUES (1, 'reception', 'Reception One', 'hash', 'reception')",
                [],
            )
            .expect("user");
        drop(connection);

        let response = issue(
            &path,
            &seeded_user(),
            crate::services::lan_guard::loopback(),
        )
        .expect("issue");
        let slot: SessionSlot = Arc::new(Mutex::new(None));
        let fake_state = AppState {
            db_path: path.clone(),
            session: slot.clone(),
            events: crate::services::events::EventBus::new(),
        };
        restore(&fake_state, &response.token)
            .expect("restore")
            .expect("user");
        let user = authenticate(&path, &slot, &[Capability::Desk]).expect("authenticate");
        assert_eq!(user.username, "reception");
        let forbidden = authenticate(&path, &slot, &[Capability::Consult])
            .expect_err("reception has no consult capability");
        assert_eq!(forbidden.code(), "FORBIDDEN");
        assert!(
            forbidden.to_string().contains("Consultations & calls"),
            "message should name the missing capability: {forbidden}"
        );
        assert!(
            forbidden.to_string().contains("Reception"),
            "message should name the role: {forbidden}"
        );
        let data = forbidden.data().expect("structured detail");
        assert_eq!(data["critical"], serde_json::json!(true));
        assert_eq!(data["missingCapabilities"], serde_json::json!(["consult"]));

        clear(&fake_state).expect("clear");
        assert!(authenticate(&path, &slot, &[Capability::Desk]).is_err());
        std::fs::remove_file(path).ok();
    }
}
