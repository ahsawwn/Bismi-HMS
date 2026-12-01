-- Phones that can be woken by a push. Signing out or an expired session
-- removes the phone with it.
CREATE TABLE push_tokens (
  device_token TEXT PRIMARY KEY,
  session_token TEXT NOT NULL UNIQUE REFERENCES sessions(token) ON DELETE CASCADE,
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
