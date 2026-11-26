-- Misc income gets an explicit payment method. Existing rows default to cash.
ALTER TABLE incomes ADD COLUMN payment_method TEXT NOT NULL DEFAULT 'cash';

-- Staff (separate from doctors; doctors are who treat patients, staff is who you employ)
CREATE TABLE staff (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  role TEXT NOT NULL CHECK (role IN ('doctor','nurse','receptionist','technician','admin','cleaner','other')),
  phone TEXT,
  monthly_salary_paise INTEGER NOT NULL DEFAULT 0,
  joined_on TEXT,                                   -- ISO date, nullable
  active INTEGER NOT NULL DEFAULT 1,
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_staff_active ON staff(active);

-- Monthly salary payments
CREATE TABLE salary_payments (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  staff_id INTEGER NOT NULL REFERENCES staff(id),
  month TEXT NOT NULL,                              -- 'YYYY-MM'
  amount_paise INTEGER NOT NULL CHECK (amount_paise >= 0),
  paid_on TEXT NOT NULL,                            -- ISO date
  payment_method TEXT NOT NULL CHECK (payment_method IN ('cash','bank','online')),
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE UNIQUE INDEX idx_salary_staff_month ON salary_payments(staff_id, month);
CREATE INDEX idx_salary_paid_on ON salary_payments(paid_on);

-- Daily records (Day Book)
CREATE TABLE daily_records (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  business_date TEXT NOT NULL UNIQUE,               -- ISO date, one record per day
  opening_balance_paise INTEGER NOT NULL DEFAULT 0,
  total_income_paise INTEGER NOT NULL DEFAULT 0,
  total_expense_paise INTEGER NOT NULL DEFAULT 0,
  total_payroll_paise INTEGER NOT NULL DEFAULT 0,
  closing_balance_paise INTEGER NOT NULL DEFAULT 0,
  status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','finalized')),
  finalized_at TEXT,
  finalized_by TEXT,
  reopened_at TEXT,
  reopened_reason TEXT,
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_daily_records_date ON daily_records(business_date);
CREATE INDEX idx_daily_records_status ON daily_records(status);
