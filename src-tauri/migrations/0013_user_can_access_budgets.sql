-- Permiso para que un usuario local (owner/staff) entre al módulo web de
-- presupuestos (planes de tratamiento). Se otorga desde la app web, nunca
-- desde el escritorio -- el escritorio solo lee/consume presupuestos, no
-- gestiona quién tiene acceso. Default 0: ningún usuario existente gana
-- acceso solo por correr esta migración.
ALTER TABLE users ADD COLUMN can_access_budgets INTEGER NOT NULL DEFAULT 0 CHECK (can_access_budgets IN (0,1));
