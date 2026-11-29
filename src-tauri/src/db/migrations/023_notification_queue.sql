-- Per-user notification queue for the notification center and SSE stream.
-- Appended after 022_lan_override.sql; runs as user_version 27.
-- Rows are written only through services::notification_worker::enqueue_and_broadcast.

CREATE TABLE notification_queue (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL REFERENCES users(id),
  sender_user_id INTEGER REFERENCES users(id),
  kind TEXT NOT NULL,
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  payload TEXT NOT NULL DEFAULT '{}',
  scheduled_for TEXT NOT NULL DEFAULT (datetime('now')),
  delivered_at TEXT,
  read_at TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_notification_queue_user
  ON notification_queue(user_id, read_at, scheduled_for DESC, id DESC);
CREATE INDEX idx_notification_queue_due
  ON notification_queue(delivered_at, scheduled_for);
CREATE INDEX idx_notification_queue_sender
  ON notification_queue(sender_user_id, kind, created_at);
