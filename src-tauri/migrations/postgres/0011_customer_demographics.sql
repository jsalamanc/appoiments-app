-- Equivalente Postgres de ../0011_customer_demographics.sql.
-- TEXT (no DATE): el modelo Rust mapea esta columna a Option<String> igual
-- que el resto de los campos opcionales del cliente (email, document), sin
-- introducir una ruta de decodificación de fecha aparte solo para este caso.
ALTER TABLE customers ADD COLUMN birth_date TEXT;
ALTER TABLE customers ADD COLUMN sex TEXT CHECK (sex IS NULL OR sex IN ('M', 'F', 'O'));
ALTER TABLE customers ADD COLUMN address TEXT;
