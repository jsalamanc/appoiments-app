-- Datos demográficos opcionales del cliente: fecha de nacimiento, sexo y
-- dirección. Igual que email/document (migración 0005), son opcionales — una
-- venta o cita rápida no debe obligar a capturarlos.
ALTER TABLE customers ADD COLUMN birth_date TEXT;
ALTER TABLE customers ADD COLUMN sex TEXT CHECK (sex IS NULL OR sex IN ('M', 'F', 'O'));
ALTER TABLE customers ADD COLUMN address TEXT;
