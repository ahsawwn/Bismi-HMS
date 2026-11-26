-- All money is stored as integer paisa and displayed as PKR throughout the app.
-- Normalize the earlier placeholder value so settings and formatting agree.
UPDATE settings SET value = 'PKR', updated_at = datetime('now') WHERE key = 'currency';
