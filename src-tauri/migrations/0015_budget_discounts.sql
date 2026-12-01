-- Descuento por porcentaje en presupuestos: o bien uno global sobre todo el
-- presupuesto (`budgets.discount_percent`), o bien uno por ítem
-- (`budget_items.discount_percent`) -- son excluyentes entre sí, igual que
-- las demás reglas de negocio de presupuestos, la app web (budgetsService.ts)
-- es quien lo valida, no una constraint acá. El escritorio no crea ni edita
-- presupuestos (ver nota en 0014_budgets.sql) así que tampoco necesita
-- recalcular nada con esta columna.
ALTER TABLE budgets ADD COLUMN discount_percent REAL
  CHECK (discount_percent IS NULL OR (discount_percent >= 0 AND discount_percent <= 100));

ALTER TABLE budget_items ADD COLUMN discount_percent REAL
  CHECK (discount_percent IS NULL OR (discount_percent >= 0 AND discount_percent <= 100));
