-- Equivalente Postgres de ../0014_budgets.sql.
CREATE TABLE budgets (
  id TEXT PRIMARY KEY,
  customer_id TEXT NOT NULL REFERENCES customers (id) ON DELETE RESTRICT,
  title TEXT NOT NULL,
  notes TEXT,
  total INTEGER NOT NULL CHECK (total >= 0),
  status TEXT NOT NULL DEFAULT 'draft'
    CHECK (status IN ('draft','sent','approved','completed','expired','rejected')),
  expires_after_days INTEGER CHECK (expires_after_days IS NULL OR expires_after_days > 0),
  last_activity_at TIMESTAMPTZ,
  created_by TEXT REFERENCES users (id) ON DELETE SET NULL,
  sent_at TIMESTAMPTZ,
  decided_at TIMESTAMPTZ,
  decided_by TEXT REFERENCES users (id) ON DELETE SET NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX budgets_customer_id_idx ON budgets (customer_id);
CREATE INDEX budgets_status_idx ON budgets (status);

CREATE TABLE budget_items (
  id TEXT PRIMARY KEY,
  budget_id TEXT NOT NULL REFERENCES budgets (id) ON DELETE CASCADE,
  item_type TEXT NOT NULL CHECK (item_type IN ('product','service','package','custom')),
  product_id TEXT REFERENCES products (id) ON DELETE SET NULL,
  service_id TEXT REFERENCES services (id) ON DELETE SET NULL,
  package_id TEXT REFERENCES packages (id) ON DELETE SET NULL,
  name TEXT NOT NULL,
  unit_price INTEGER NOT NULL CHECK (unit_price >= 0),
  quantity INTEGER NOT NULL DEFAULT 1 CHECK (quantity > 0),
  consumed_quantity INTEGER NOT NULL DEFAULT 0 CHECK (consumed_quantity >= 0),
  line_total INTEGER NOT NULL CHECK (line_total >= 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CHECK (consumed_quantity <= quantity)
);
CREATE INDEX budget_items_budget_id_idx ON budget_items (budget_id);
