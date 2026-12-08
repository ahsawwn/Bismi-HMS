-- QR attendance: the reception PC (the "attendance station") shows a one-time
-- token as a QR code plus a 6-digit manual code. A phone scan (or the typed
-- code) proves the person is at reception. Tokens live 60 s and are spent by a
-- single UPDATE ... WHERE used_at IS NULL AND expires_at > now.
CREATE TABLE qr_attendance_tokens (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  token TEXT NOT NULL UNIQUE,
  manual_code TEXT NOT NULL CHECK (length(manual_code) = 6),
  displayed_on_device TEXT NOT NULL,
  issued_by INTEGER REFERENCES users(id),
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  expires_at TEXT NOT NULL,
  used_by_user_id INTEGER REFERENCES users(id),
  used_at TEXT,
  action TEXT CHECK (action IN ('check_in','check_out','pause','resume','shift_close')),
  client_ip TEXT
);
CREATE INDEX idx_qr_tokens_expires ON qr_attendance_tokens(expires_at);
CREATE INDEX idx_qr_tokens_unused ON qr_attendance_tokens(used_at) WHERE used_at IS NULL;
CREATE INDEX idx_qr_tokens_code ON qr_attendance_tokens(manual_code, expires_at);

-- Wrong manual codes per user; 5 in 10 minutes lock manual entry for a while.
CREATE TABLE qr_code_failures (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL REFERENCES users(id),
  failed_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_qr_code_failures_user ON qr_code_failures(user_id, failed_at);

-- Append-only attendance timeline; worked time is computed from it.
-- (No session column: `sessions` is keyed by its bearer token, which must
-- never be copied into an audit table. The client address goes in metadata.)
CREATE TABLE attendance_events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL REFERENCES users(id),
  event_type TEXT NOT NULL CHECK (event_type IN ('check_in','check_out','pause','resume','shift_close')),
  event_at TEXT NOT NULL DEFAULT (datetime('now')),
  method TEXT NOT NULL CHECK (method IN ('qr_scan','qr_code','otp','admin_override','manual')),
  qr_token_id INTEGER REFERENCES qr_attendance_tokens(id),
  shift_id INTEGER REFERENCES shifts(id),
  metadata TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_attendance_events_user_date ON attendance_events(user_id, event_at);
CREATE INDEX idx_attendance_events_type ON attendance_events(event_type);

CREATE TRIGGER attendance_events_no_update BEFORE UPDATE ON attendance_events
BEGIN
  SELECT RAISE(ABORT, 'attendance events are append-only');
END;
CREATE TRIGGER attendance_events_no_delete BEFORE DELETE ON attendance_events
BEGIN
  SELECT RAISE(ABORT, 'attendance events are append-only');
END;

-- A staff member without a usable QR asks an admin to record the action.
CREATE TABLE attendance_override_requests (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL REFERENCES users(id),
  action TEXT NOT NULL CHECK (action IN ('check_in','check_out','pause','resume','shift_close')),
  reason TEXT,
  shift_id INTEGER REFERENCES shifts(id),
  closing_cash_paise INTEGER CHECK (closing_cash_paise IS NULL OR closing_cash_paise >= 0),
  status TEXT NOT NULL DEFAULT 'pending'
    CHECK (status IN ('pending','approved','rejected','cancelled')),
  requested_at TEXT NOT NULL DEFAULT (datetime('now')),
  decided_by INTEGER REFERENCES users(id),
  decided_at TEXT,
  decision_note TEXT
);
CREATE UNIQUE INDEX idx_override_one_pending
  ON attendance_override_requests(user_id) WHERE status = 'pending';
CREATE INDEX idx_override_status ON attendance_override_requests(status, requested_at);

-- shift_close_otps stays: OTP is the fallback when QR is off or the
-- "Manual OTP fallback" setting is on.
INSERT OR IGNORE INTO settings (key, value) VALUES
  ('qr_attendance.enabled', 'true'),
  ('qr_attendance.token_ttl_seconds', '60'),
  ('qr_attendance.refresh_interval_seconds', '45'),
  ('qr_attendance.require_lan', 'true'),
  ('qr_attendance.otp_fallback', 'false');

-- Backfill the timeline from the attendance pairs recorded so far.
INSERT INTO attendance_events (user_id, event_type, event_at, method)
SELECT user_id, 'check_in', check_in_at, 'manual' FROM attendance WHERE check_in_at IS NOT NULL;
INSERT INTO attendance_events (user_id, event_type, event_at, method)
SELECT user_id, 'check_out', check_out_at,
       CASE WHEN shift_close_otp_id IS NULL THEN 'manual' ELSE 'otp' END
FROM attendance WHERE check_out_at IS NOT NULL;
