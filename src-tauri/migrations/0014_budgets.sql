-- Presupuestos (planes de tratamiento): un cliente aprueba un conjunto de
-- sesiones/productos a cierto precio y los va consumiendo con el tiempo (ej.
-- 12 sesiones estéticas que puede retomar aunque falte a alguna). Se
-- gestionan por completo desde la app web (crear/editar/enviar/aprobar) --
-- el escritorio nunca crea ni edita un presupuesto, solo lee el saldo
-- pendiente de un cliente y marca consumo al completar una cita/venta (ver
-- `repositories::budgets` y
-- `repositories::appointments::complete_with_sale`). No hay FK hacia
-- `sales`/`appointments`: es informativo a propósito, no reserva inventario
-- ni genera una venta real por sí mismo.
CREATE TABLE budgets (
  id TEXT PRIMARY KEY,
  customer_id TEXT NOT NULL REFERENCES customers (id) ON DELETE RESTRICT,
  title TEXT NOT NULL,
  notes TEXT,
  total INTEGER NOT NULL CHECK (total >= 0),
  status TEXT NOT NULL DEFAULT 'draft'
    CHECK (status IN ('draft','sent','approved','completed','expired','rejected')),
  -- NULL = nunca vence. Si no es NULL, un job programado en el backend de la
  -- nube marca `expired` cuando `last_activity_at` lleva más de este tiempo.
  expires_after_days INTEGER CHECK (expires_after_days IS NULL OR expires_after_days > 0),
  last_activity_at TEXT,
  created_by TEXT REFERENCES users (id) ON DELETE SET NULL,
  sent_at TEXT,
  decided_at TEXT,
  decided_by TEXT REFERENCES users (id) ON DELETE SET NULL,
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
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
  -- `name`/`unit_price`/`line_total` son una foto al momento de presupuestar
  -- (igual que `sale_items.name_snapshot`): cambios posteriores de precio o
  -- nombre en el catálogo, o incluso su borrado lógico, no alteran un
  -- presupuesto ya creado.
  name TEXT NOT NULL,
  unit_price INTEGER NOT NULL CHECK (unit_price >= 0),
  quantity INTEGER NOT NULL DEFAULT 1 CHECK (quantity > 0),
  consumed_quantity INTEGER NOT NULL DEFAULT 0 CHECK (consumed_quantity >= 0),
  line_total INTEGER NOT NULL CHECK (line_total >= 0),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  CHECK (consumed_quantity <= quantity)
);
CREATE INDEX budget_items_budget_id_idx ON budget_items (budget_id);
