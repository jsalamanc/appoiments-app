-- Apellido(s) del cliente, opcional -- mismo criterio que email/document
-- (0005) y los demográficos (0011): una venta/cita rápida no debe obligar a
-- capturarlo. Separado de `name` (que sigue siendo nombre1+nombre2) para
-- poder importar datos que ya vienen con nombre y apellido en campos
-- distintos (ver scripts/import_personas.py).
ALTER TABLE customers ADD COLUMN last_name TEXT;
