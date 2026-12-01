-- Equivalente Postgres de ../0013_user_can_access_budgets.sql.
ALTER TABLE users ADD COLUMN can_access_budgets BOOLEAN NOT NULL DEFAULT FALSE;
