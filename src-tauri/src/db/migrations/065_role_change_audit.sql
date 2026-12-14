-- Structured metadata for audit_log rows, so a role-capability change can
-- carry {capability, roleCode, affectedUserCount, wasCritical} for the
-- Settings -> Roles "Recent changes" list and its one-step undo. Nullable:
-- every existing row and every other caller of audit_service::record_in
-- keeps working unchanged.
ALTER TABLE audit_log ADD COLUMN metadata TEXT;
