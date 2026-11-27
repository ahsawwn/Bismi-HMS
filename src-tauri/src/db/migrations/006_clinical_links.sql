-- Explicit lab-item → charge linkage and one-to-one clinical records.
-- Appended after 005_auth_queue_ui.sql, so this runs as user_version 8.

ALTER TABLE lab_order_items ADD COLUMN charge_id INTEGER REFERENCES visit_charges(id);
CREATE INDEX idx_lab_order_items_charge ON lab_order_items(charge_id);

-- A visit has at most one consultation and one queue token. Services enforce
-- the same rules; the indexes make them durable under concurrent writes.
CREATE UNIQUE INDEX idx_consultations_visit_one ON consultations(visit_id);
CREATE UNIQUE INDEX idx_visit_tokens_visit_one ON visit_tokens(visit_id);
