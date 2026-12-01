-- Equivalente Postgres de ../0015_budget_discounts.sql.
ALTER TABLE budgets ADD COLUMN discount_percent NUMERIC(5, 2)
  CHECK (discount_percent IS NULL OR (discount_percent >= 0 AND discount_percent <= 100));

ALTER TABLE budget_items ADD COLUMN discount_percent NUMERIC(5, 2)
  CHECK (discount_percent IS NULL OR (discount_percent >= 0 AND discount_percent <= 100));
