-- LAN-restricted attendance and OTP-gated shift closing.
CREATE TABLE attendance (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL REFERENCES users(id),
  business_date TEXT NOT NULL,
  check_in_at TEXT NOT NULL DEFAULT (datetime('now')),
  check_out_at TEXT,
  check_in_ip TEXT,
  check_out_ip TEXT,
  worked_minutes INTEGER,
  shift_close_otp_id INTEGER,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_attendance_user_date ON attendance(user_id, business_date);

CREATE TABLE shift_close_otps (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL REFERENCES users(id),
  otp_code TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  used_at TEXT,
  created_by INTEGER REFERENCES users(id),
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  -- Wrong guesses; the code is burned after 5 so 6 digits cannot be brute-forced.
  failed_attempts INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_otp_user_used ON shift_close_otps(user_id, used_at);

-- Client address recorded when a session is created. Tauri IPC sessions store
-- the loopback address; HTTP sessions store the LAN peer address.
ALTER TABLE sessions ADD COLUMN last_client_ip TEXT;
