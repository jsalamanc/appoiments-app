#!/usr/bin/env python3
"""Importa clientes desde un .xlsx a la tabla `customers` de un negocio de
Aura Studio (Postgres).

No depende de librerías externas (nada de `pip install`): un .xlsx es un
.zip con XML adentro, así que se lee directo con `zipfile` + `xml` de la
librería estándar. Genera un archivo .sql (INSERT ... ON CONFLICT DO
NOTHING, uno por fila) que se aplica con `psql` -- ya sea a mano, o pasando
--apply para que este mismo script lo corra.

Requiere que la base de destino ya tenga las columnas `last_name` (migración
0012) y `birth_date`/`sex`/`address` (migración 0011) -- correr esas
migraciones contra esa base ANTES de importar (abriendo la app apuntada a
ese negocio con esta versión del código ya alcanza, sqlx las aplica solo; o
a mano con `psql $CONN -f src-tauri/migrations/postgres/0011_customer_demographics.sql`
y el 0012 después).

Columnas esperadas en la hoja 1 del Excel (fila 1 = encabezados):
  persona_id, identificacion, nombre1, nombre2, apellido1, apellido2,
  fecha_nac, sexo, telefono, direccion, email

Uso:
  # 1) Solo generar el .sql, revisarlo, y aplicarlo a mano:
  python3 scripts/import_personas.py personas.xlsx --out import.sql
  psql "$CONN" -v ON_ERROR_STOP=1 -f import.sql

  # 2) Generar y aplicar en el mismo paso:
  python3 scripts/import_personas.py personas.xlsx --conn "postgresql://user:pass@host:port/client_xxx" --apply
"""
import argparse
import re
import subprocess
import sys
import uuid
import zipfile
from xml.etree import ElementTree as ET

NS = {"a": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}

# Letra de columna (según la fila de encabezados) -> nombre de campo del Excel.
COLUMNS = {
    "A": "persona_id",
    "B": "identificacion",
    "C": "nombre1",
    "D": "nombre2",
    "E": "apellido1",
    "F": "apellido2",
    "G": "fecha_nac",
    "H": "sexo",
    "I": "telefono",
    "J": "direccion",
    "K": "email",
}


def read_sheet(path):
    with zipfile.ZipFile(path) as z:
        shared = []
        if "xl/sharedStrings.xml" in z.namelist():
            root = ET.parse(z.open("xl/sharedStrings.xml")).getroot()
            for si in root.findall("a:si", NS):
                shared.append("".join(t.text or "" for t in si.findall(".//a:t", NS)))

        root = ET.parse(z.open("xl/worksheets/sheet1.xml")).getroot()
        rows = []
        for row in root.find("a:sheetData", NS).findall("a:row", NS):
            cells = {}
            for c in row.findall("a:c", NS):
                col = re.match(r"([A-Z]+)\d+", c.get("r")).group(1)
                v = c.find("a:v", NS)
                val = v.text if v is not None else None
                if c.get("t") == "s" and val is not None:
                    val = shared[int(val)]
                cells[col] = val
            rows.append(cells)
    return rows


def clean_numeric_text(raw):
    """Excel guarda los enteros largos (cédulas, teléfonos) como texto en
    notación científica (ej. '1.118871492E9') -- los vuelve a su forma
    normal. Si no es numérico (ej. una cédula con guion), lo deja tal cual."""
    if raw is None:
        return None
    raw = raw.strip()
    if not raw:
        return None
    try:
        f = float(raw)
    except ValueError:
        return raw
    return str(int(f)) if f.is_integer() else raw


def sql_literal(value):
    if value is None or value == "":
        return "NULL"
    return "'" + str(value).replace("'", "''") + "'"


def build_statements(data_rows):
    seen_emails = set()
    seen_docs = set()
    statements = []
    stats = {"blank": 0, "sin_nombre_o_telefono": 0, "email_duplicado": 0, "importadas": 0}

    for cells in data_rows:
        row = {field: cells.get(col) for col, field in COLUMNS.items()}
        if not any(row.values()):
            stats["blank"] += 1
            continue

        nombre1 = (row.get("nombre1") or "").strip()
        nombre2 = (row.get("nombre2") or "").strip()
        apellido1 = (row.get("apellido1") or "").strip()
        apellido2 = (row.get("apellido2") or "").strip()
        telefono = clean_numeric_text(row.get("telefono"))
        identificacion = clean_numeric_text(row.get("identificacion"))
        email_raw = (row.get("email") or "").strip()
        email = email_raw.lower() if email_raw else None

        name = " ".join(p for p in (nombre1, nombre2) if p)
        last_name = " ".join(p for p in (apellido1, apellido2) if p) or None

        # `phone` es NOT NULL en `customers` -- sin nombre o sin teléfono, la
        # fila no se puede insertar tal cual, se ignora.
        if not name or not telefono:
            stats["sin_nombre_o_telefono"] += 1
            continue

        if email:
            if email in seen_emails:
                stats["email_duplicado"] += 1
                email = None  # se importa igual, pero sin el email repetido
            else:
                seen_emails.add(email)

        document = identificacion
        if document:
            key = document.lower()
            if key in seen_docs:
                document = None
            else:
                seen_docs.add(key)

        values = [
            sql_literal(str(uuid.uuid4())),
            sql_literal(name),
            sql_literal(telefono),
            sql_literal(email),
            sql_literal(document),
            sql_literal(row.get("fecha_nac")),
            sql_literal(row.get("sexo")),
            sql_literal(row.get("direccion")),
            sql_literal(last_name),
        ]
        statements.append(
            "INSERT INTO customers (id, name, phone, email, document, birth_date, sex, address, last_name) "
            f"VALUES ({', '.join(values)}) ON CONFLICT DO NOTHING;"
        )
        stats["importadas"] += 1

    return statements, stats


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("xlsx", help="Ruta al .xlsx con las columnas esperadas")
    parser.add_argument("--out", default="import_personas.sql", help="Archivo .sql de salida")
    parser.add_argument("--conn", help="Connection string de Postgres (postgresql://user:pass@host:port/db)")
    parser.add_argument("--apply", action="store_true", help="Correr `psql --conn -f out` automáticamente")
    args = parser.parse_args()

    if args.apply and not args.conn:
        parser.error("--apply necesita --conn")

    raw_rows = read_sheet(args.xlsx)
    if not raw_rows:
        print("El Excel no tiene filas.", file=sys.stderr)
        sys.exit(1)
    data_rows = raw_rows[1:]  # la primera fila es el encabezado

    statements, stats = build_statements(data_rows)

    with open(args.out, "w", encoding="utf-8") as f:
        f.write("BEGIN;\n")
        f.write("\n".join(statements))
        f.write("\nCOMMIT;\n")

    print(f"Filas en el Excel (sin contar encabezado): {len(data_rows)}")
    print(f"  vacías, ignoradas: {stats['blank']}")
    print(f"  sin nombre o sin teléfono, ignoradas: {stats['sin_nombre_o_telefono']}")
    print(f"  con email duplicado (se importan sin email): {stats['email_duplicado']}")
    print(f"  a importar: {stats['importadas']}")
    print(f"SQL generado en: {args.out}")

    if args.apply:
        print("Aplicando con psql...")
        subprocess.run(["psql", args.conn, "-v", "ON_ERROR_STOP=1", "-f", args.out], check=True)


if __name__ == "__main__":
    main()
