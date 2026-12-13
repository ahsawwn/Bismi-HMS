-- Migration 054: Expense attribution to staff/doctors + kind classification
-- Adds attributed_to_type, attributed_to_id, and expense_kind columns to expenses table
-- All existing expenses remain un-attributed (attributed_to_type=NULL, attributed_to_id=NULL, expense_kind='general')

-- Add attributed_to_type column
ALTER TABLE expenses ADD COLUMN attributed_to_type TEXT
  CHECK (attributed_to_type IN ('staff','doctor','none') OR attributed_to_type IS NULL);

-- Add attributed_to_id column
ALTER TABLE expenses ADD COLUMN attributed_to_id INTEGER;

-- Add expense_kind column (default 'general', existing rows get 'general')
ALTER TABLE expenses ADD COLUMN expense_kind TEXT NOT NULL DEFAULT 'general'
  CHECK (expense_kind IN ('general','salary_advance','reimbursement','bonus','penalty','loan','training','other'));

-- Create index for attribution lookups
CREATE INDEX idx_expenses_attributed ON expenses(attributed_to_type, attributed_to_id);

-- Update existing rows: set expense_kind='general' for all existing (already the default)
UPDATE expenses SET expense_kind = 'general' WHERE expense_kind IS NULL;

-- Comment: The following is safe because attributed_to_type IS NULL for all existing rows,
-- and expense_kind defaults to 'general'. No existing data is changed.