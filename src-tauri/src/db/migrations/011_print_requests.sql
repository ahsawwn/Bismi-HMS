-- Reception asks the lab to release lab reports / print packets before printing.
-- Prescriptions and invoices are auto-approved at creation.
CREATE TABLE print_requests (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    visit_id INTEGER NOT NULL REFERENCES visits(id) ON DELETE CASCADE,
    lab_order_id INTEGER REFERENCES lab_orders(id) ON DELETE SET NULL,
    kind TEXT NOT NULL
        CHECK (kind IN ('lab_report', 'prescription', 'invoice', 'packet')),
    requested_by TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'approved', 'rejected', 'cancelled', 'printed')),
    reason TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    resolved_at TEXT,
    resolved_by TEXT,
    printed_at TEXT
);
CREATE INDEX idx_print_requests_status ON print_requests(status);
CREATE INDEX idx_print_requests_visit ON print_requests(visit_id);
