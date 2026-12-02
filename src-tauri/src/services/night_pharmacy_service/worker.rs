//! Every 5 minutes: close a cycle whose morning has come, open tonight's when
//! none has run. Started from app setup (not the LAN server), so it runs even
//! with `server.enabled` off. Failures are logged and retried on the next tick;
//! the page shows a missed open or an overdue close.

use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::NaiveDateTime;
use serde_json::json;

use super::{close_cycle_at, day, now, open_cycle_at, Schedule, SYSTEM};
use crate::db::{
    self,
    repositories::{night_cycle_repo, night_item_repo, user_repo},
};
use crate::errors::AppError;
use crate::models::notification::NewNotification;
use crate::models::user::Role;
use crate::services::events::EventBus;
use crate::services::notification_worker::enqueue_and_broadcast;

pub const INTERVAL: Duration = Duration::from_secs(5 * 60);
pub const KIND: &str = "night_pharmacy";

pub async fn run(db_path: PathBuf, events: EventBus) {
    let mut interval = tokio::time::interval(INTERVAL);
    loop {
        interval.tick().await;
        let path = db_path.clone();
        let bus = events.clone();
        match tokio::task::spawn_blocking(move || tick(&path, &bus, now())).await {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => eprintln!("night pharmacy worker: {error}"),
            Err(error) => eprintln!("night pharmacy worker task failed: {error}"),
        }
    }
}

/// What the tick did, for tests and logs.
#[derive(Debug, PartialEq, Eq)]
pub enum Tick {
    Idle,
    Opened(i64),
    Closed(i64),
}

pub fn tick(db_path: &Path, events: &EventBus, at: NaiveDateTime) -> Result<Tick, AppError> {
    let connection = db::open(db_path)?;
    let schedule = Schedule::load(&connection)?;
    if let Some(cycle) = night_cycle_repo::open_cycle(&connection)? {
        if schedule.auto_close && at >= schedule.due_close(&cycle.business_date)? {
            drop(connection);
            let outcome =
                close_cycle_at(db_path, SYSTEM, false, true, Some("auto-close".into()), at)?;
            let short = short_for_tonight(db_path, at)?;
            let mut body = outcome.warnings.clone();
            if !short.is_empty() {
                body.push(format!(
                    "Main pharmacy is below night par for: {}",
                    short.join(", ")
                ));
            }
            notify(
                db_path,
                events,
                "Night pharmacy closed — stock returned",
                &body,
                outcome.cycle.id,
            )?;
            return Ok(Tick::Closed(outcome.cycle.id));
        }
        return Ok(Tick::Idle);
    }
    if !schedule.in_night(at)
        || !schedule.should_auto_open(at)
        || night_cycle_repo::ran_since(&connection, &schedule.night_start(at))?
    {
        return Ok(Tick::Idle);
    }
    drop(connection);
    let outcome = open_cycle_at(db_path, SYSTEM, false, true, Some("auto-open".into()), at)?;
    if !outcome.warnings.is_empty() {
        notify(
            db_path,
            events,
            "Night pharmacy opened — check restock",
            &outcome.warnings,
            outcome.cycle.id,
        )?;
    }
    Ok(Tick::Opened(outcome.cycle.id))
}

/// Night items whose main-pharmacy stock cannot cover tonight's par.
fn short_for_tonight(db_path: &Path, at: NaiveDateTime) -> Result<Vec<String>, AppError> {
    let items = night_item_repo::list(&db::open(db_path)?, &day(at), true)?;
    Ok(items
        .into_iter()
        .filter(|item| item.main_stock_qty < item.reorder_par)
        .map(|item| {
            format!(
                "{} ({}/{})",
                item.name, item.main_stock_qty, item.reorder_par
            )
        })
        .collect())
}

/// Pharmacy users hear about it; admins too when no pharmacy user is active.
fn notify(
    db_path: &Path,
    events: &EventBus,
    title: &str,
    lines: &[String],
    cycle_id: i64,
) -> Result<(), AppError> {
    if lines.is_empty() {
        return Ok(());
    }
    let users = user_repo::list(&db::open(db_path)?)?;
    let active = users.iter().filter(|user| user.active);
    let mut to: Vec<i64> = active
        .clone()
        .filter(|u| u.role == Role::Pharmacy)
        .map(|u| u.id)
        .collect();
    if to.is_empty() {
        to = active
            .filter(|u| u.role == Role::Admin)
            .map(|u| u.id)
            .collect();
    }
    let mut body = lines.join(" · ");
    body.truncate(body.char_indices().nth(480).map_or(body.len(), |(i, _)| i));
    for user_id in to {
        enqueue_and_broadcast(
            db_path,
            events,
            NewNotification {
                user_id,
                sender_user_id: None,
                kind: KIND.into(),
                title: title.into(),
                body: body.clone(),
                payload: json!({ "cycle_id": cycle_id }),
                scheduled_for: None,
            },
        )?;
    }
    Ok(())
}
