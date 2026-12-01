-- Lab intake sends a 'billing_handoff' to reception, which the original CHECK
-- refused, so every intake failed. SQLite cannot alter a CHECK: rebuild the
-- table with the same rows, ids, indexes and id counter.
CREATE TABLE print_requests_v33 (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    visit_id INTEGER NOT NULL REFERENCES visits(id) ON DELETE CASCADE,
    lab_order_id INTEGER REFERENCES lab_orders(id) ON DELETE SET NULL,
    kind TEXT NOT NULL
        CHECK (kind IN ('lab_report', 'prescription', 'invoice', 'packet', 'billing_handoff')),
    requested_by TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'approved', 'rejected', 'cancelled', 'printed')),
    reason TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    resolved_at TEXT,
    resolved_by TEXT,
    printed_at TEXT
);
INSERT INTO print_requests_v33
  (id, visit_id, lab_order_id, kind, requested_by, status, reason,
   created_at, resolved_at, resolved_by, printed_at)
SELECT id, visit_id, lab_order_id, kind, requested_by, status, reason,
       created_at, resolved_at, resolved_by, printed_at
FROM print_requests;

-- Keep the counter, so an id from a deleted request is never used again.
DELETE FROM sqlite_sequence WHERE name = 'print_requests_v33';
INSERT INTO sqlite_sequence (name, seq)
  SELECT 'print_requests_v33', seq FROM sqlite_sequence WHERE name = 'print_requests';

DROP TABLE print_requests;
ALTER TABLE print_requests_v33 RENAME TO print_requests;
CREATE INDEX idx_print_requests_status ON print_requests(status);
CREATE INDEX idx_print_requests_visit ON print_requests(visit_id);
