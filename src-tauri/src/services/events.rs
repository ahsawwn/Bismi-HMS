use serde::Serialize;
use tokio::sync::broadcast;

/// Buffered events per subscriber before a slow client starts lagging. A
/// lagging client receives a `resync` event and refetches over HTTP.
const CHANNEL_CAPACITY: usize = 256;

/// Real-time events pushed to LAN clients over `GET /api/events`.
/// Each variant names who may receive it; `is_for` is the only filter.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AppEvent {
    #[serde(rename_all = "camelCase")]
    Notification {
        user_id: i64,
        notification_id: i64,
        title: String,
        body: String,
        kind: String,
    },
    /// A new chat message, one event per member except the sender. Never a
    /// `notification_queue` row: chat stays out of the bell and push wake.
    #[serde(rename_all = "camelCase")]
    ChatMessage {
        user_id: i64,
        group_id: i64,
        group_name: String,
        message_id: i64,
        sender_name: String,
        body_preview: String,
    },
    /// A message was edited or deleted; members refetch the thread.
    #[serde(rename_all = "camelCase")]
    ChatUpdate {
        user_id: i64,
        group_id: i64,
        message_id: i64,
    },
    /// An attendance-station code was spent; the station that issued it shows
    /// a fresh one at once. Sent only to the login that issued the code.
    #[serde(rename_all = "camelCase")]
    AttendanceQrUsed {
        user_id: i64,
        device_id: String,
        token_id: i64,
    },
}

impl AppEvent {
    /// The SSE `event:` name the browser listens for.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Notification { .. } => "notification",
            Self::ChatMessage { .. } => "chat_message",
            Self::ChatUpdate { .. } => "chat_update",
            Self::AttendanceQrUsed { .. } => "attendance_qr_used",
        }
    }

    /// A client only receives events addressed to its own user.
    pub fn is_for(&self, user_id: i64) -> bool {
        match self {
            Self::Notification { user_id: target, .. }
            | Self::ChatMessage { user_id: target, .. }
            | Self::ChatUpdate { user_id: target, .. }
            | Self::AttendanceQrUsed { user_id: target, .. } => *target == user_id,
        }
    }
}

/// The in-process broadcast channel, created once at boot and held by `AppState`.
#[derive(Debug, Clone)]
pub struct EventBus {
    sender: broadcast::Sender<AppEvent>,
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

impl EventBus {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(CHANNEL_CAPACITY);
        Self { sender }
    }

    /// Publishing never fails the caller: with no subscribers the event is
    /// simply dropped, and the row stays in `notification_queue` for polling.
    pub fn publish(&self, event: AppEvent) {
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AppEvent> {
        self.sender.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(user_id: i64) -> AppEvent {
        AppEvent::Notification {
            user_id,
            notification_id: 1,
            title: "t".into(),
            body: "b".into(),
            kind: "staff_call".into(),
        }
    }

    #[test]
    fn events_are_filtered_by_target_user() {
        assert!(event(7).is_for(7));
        assert!(!event(7).is_for(8));
    }

    #[test]
    fn subscribers_receive_published_events() {
        let bus = EventBus::new();
        let mut receiver = bus.subscribe();
        bus.publish(event(3));
        let received = receiver.try_recv().expect("event");
        assert!(received.is_for(3));
        let json = serde_json::to_value(&received).expect("json");
        assert_eq!(json["type"], "notification");
        assert_eq!(json["notificationId"], 1);
    }
}
