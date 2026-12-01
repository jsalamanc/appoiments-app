//! Acceso de solo lectura + consumo a presupuestos (planes de tratamiento).
//! Crear/editar/enviar/aprobar un presupuesto vive exclusivamente en la app
//! web (`appoiments-cloud-backend`); este módulo solo existe para que el
//! escritorio pueda: (1) ofrecer al staff los presupuestos activos de un
//! cliente al completar una cita/venta, y (2) descontar el saldo consumido
//! en ese momento, dentro de la misma transacción que marca la cita como
//! completada (ver `repositories::appointments::complete_with_sale`).

use rusqlite::{params, Connection, Transaction};

use crate::error::{AppError, AppResult};
use crate::models::budget::{Budget, BudgetItem, BudgetItemOption, BudgetWithItems};

const ACTIVE_ITEMS_QUERY: &str = "
    SELECT b.id AS budget_id, b.title AS budget_title, bi.id AS item_id,
           bi.name AS item_name, bi.unit_price AS unit_price,
           (bi.quantity - bi.consumed_quantity) AS remaining_quantity
    FROM budget_items bi
    JOIN budgets b ON b.id = bi.budget_id
    WHERE b.customer_id = ?1 AND b.status = 'approved' AND bi.consumed_quantity < bi.quantity
    ORDER BY b.created_at ASC, bi.created_at ASC
";

fn row_to_option(row: &rusqlite::Row) -> rusqlite::Result<BudgetItemOption> {
    Ok(BudgetItemOption {
        budget_id: row.get("budget_id")?,
        budget_title: row.get("budget_title")?,
        item_id: row.get("item_id")?,
        item_name: row.get("item_name")?,
        unit_price: row.get("unit_price")?,
        remaining_quantity: row.get("remaining_quantity")?,
    })
}

pub fn list_customer_active_items(
    conn: &mut Connection,
    customer_id: String,
) -> AppResult<Vec<BudgetItemOption>> {
    let mut stmt = conn.prepare(ACTIVE_ITEMS_QUERY)?;
    let rows = stmt.query_map(params![customer_id], row_to_option)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Todos los presupuestos de un cliente (cualquier estado) con sus ítems,
/// para el detalle de cliente del escritorio -- a diferencia de
/// `list_customer_active_items`, que solo trae ítems de presupuestos
/// aprobados con saldo pendiente para el selector de consumo.
pub fn list_by_customer(
    conn: &mut Connection,
    customer_id: String,
) -> AppResult<Vec<BudgetWithItems>> {
    let mut stmt =
        conn.prepare("SELECT * FROM budgets WHERE customer_id = ?1 ORDER BY created_at DESC")?;
    let budgets = stmt
        .query_map(params![customer_id], Budget::from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut item_stmt =
        conn.prepare("SELECT * FROM budget_items WHERE budget_id = ?1 ORDER BY created_at ASC")?;
    let mut out = Vec::with_capacity(budgets.len());
    for budget in budgets {
        let items = item_stmt
            .query_map(params![budget.id], BudgetItem::from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        out.push(BudgetWithItems { budget, items });
    }
    Ok(out)
}

/// Descuenta `quantity` unidades de un ítem de presupuesto y marca el
/// presupuesto como `completed` si todos sus ítems ya quedaron consumidos.
/// Corre dentro de la transacción que ya abrió el llamador (la misma que
/// marca la cita/venta como completada) para que ambas cosas queden
/// atómicas: o se completa la cita y se descuenta el presupuesto, o ninguna.
pub fn consume_item(tx: &Transaction, budget_item_id: &str, quantity: i64) -> AppResult<()> {
    let (budget_id, remaining): (String, i64) = tx
        .query_row(
            "SELECT budget_id, quantity - consumed_quantity FROM budget_items WHERE id = ?1",
            params![budget_item_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => AppError::NotFound,
            other => AppError::from(other),
        })?;

    if quantity > remaining {
        return Err(AppError::validation(
            "La cantidad a consumir excede el saldo pendiente del presupuesto",
        ));
    }

    tx.execute(
        "UPDATE budget_items SET consumed_quantity = consumed_quantity + ?1 WHERE id = ?2",
        params![quantity, budget_item_id],
    )?;
    tx.execute(
        "UPDATE budgets SET last_activity_at = ?1 WHERE id = ?2",
        params![crate::db::now_iso(), budget_id],
    )?;

    let pending: i64 = tx.query_row(
        "SELECT COUNT(*) FROM budget_items WHERE budget_id = ?1 AND consumed_quantity < quantity",
        params![budget_id],
        |row| row.get(0),
    )?;
    if pending == 0 {
        tx.execute(
            "UPDATE budgets SET status = 'completed' WHERE id = ?1 AND status = 'approved'",
            params![budget_id],
        )?;
    }

    Ok(())
}

/// Equivalente PostgreSQL (issue #9, Fase 2).
pub mod postgres {
    use sqlx::{PgPool, Postgres, Row, Transaction};

    use crate::error::{AppError, AppResult};
    use crate::models::budget::{Budget, BudgetItem, BudgetItemOption, BudgetWithItems};

    use super::ACTIVE_ITEMS_QUERY_PG;

    pub async fn list_customer_active_items(
        pool: &PgPool,
        customer_id: String,
    ) -> AppResult<Vec<BudgetItemOption>> {
        let rows = sqlx::query(ACTIVE_ITEMS_QUERY_PG)
            .bind(customer_id)
            .fetch_all(pool)
            .await?;
        rows.iter()
            .map(|row| {
                Ok(BudgetItemOption {
                    budget_id: row.try_get("budget_id")?,
                    budget_title: row.try_get("budget_title")?,
                    item_id: row.try_get("item_id")?,
                    item_name: row.try_get("item_name")?,
                    unit_price: row.try_get("unit_price")?,
                    remaining_quantity: row.try_get("remaining_quantity")?,
                })
            })
            .collect()
    }

    /// Espejo directo de `super::list_by_customer`, sobre `sqlx`.
    pub async fn list_by_customer(
        pool: &PgPool,
        customer_id: String,
    ) -> AppResult<Vec<BudgetWithItems>> {
        let budget_rows = sqlx::query("SELECT * FROM budgets WHERE customer_id = $1 ORDER BY created_at DESC")
            .bind(&customer_id)
            .fetch_all(pool)
            .await?;

        let mut out = Vec::with_capacity(budget_rows.len());
        for row in &budget_rows {
            let budget = Budget::from_pg_row(row)?;
            let item_rows =
                sqlx::query("SELECT * FROM budget_items WHERE budget_id = $1 ORDER BY created_at ASC")
                    .bind(&budget.id)
                    .fetch_all(pool)
                    .await?;
            let items = item_rows
                .iter()
                .map(BudgetItem::from_pg_row)
                .collect::<AppResult<Vec<_>>>()?;
            out.push(BudgetWithItems { budget, items });
        }
        Ok(out)
    }

    /// Espejo directo de `super::consume_item`, sobre una transacción sqlx.
    pub async fn consume_item(
        tx: &mut Transaction<'_, Postgres>,
        budget_item_id: &str,
        quantity: i64,
    ) -> AppResult<()> {
        let row = sqlx::query(
            "SELECT budget_id, quantity - consumed_quantity AS remaining FROM budget_items WHERE id = $1",
        )
        .bind(budget_item_id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(AppError::NotFound)?;
        let budget_id: String = row.try_get("budget_id")?;
        let remaining: i64 = row.try_get("remaining")?;

        if quantity > remaining {
            return Err(AppError::validation(
                "La cantidad a consumir excede el saldo pendiente del presupuesto",
            ));
        }

        sqlx::query("UPDATE budget_items SET consumed_quantity = consumed_quantity + $1 WHERE id = $2")
            .bind(quantity)
            .bind(budget_item_id)
            .execute(&mut **tx)
            .await?;
        sqlx::query("UPDATE budgets SET last_activity_at = now() WHERE id = $1")
            .bind(&budget_id)
            .execute(&mut **tx)
            .await?;

        let pending: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM budget_items WHERE budget_id = $1 AND consumed_quantity < quantity",
        )
        .bind(&budget_id)
        .fetch_one(&mut **tx)
        .await?;
        if pending == 0 {
            sqlx::query("UPDATE budgets SET status = 'completed' WHERE id = $1 AND status = 'approved'")
                .bind(&budget_id)
                .execute(&mut **tx)
                .await?;
        }

        Ok(())
    }
}

const ACTIVE_ITEMS_QUERY_PG: &str = "
    SELECT b.id AS budget_id, b.title AS budget_title, bi.id AS item_id,
           bi.name AS item_name, bi.unit_price AS unit_price,
           (bi.quantity - bi.consumed_quantity) AS remaining_quantity
    FROM budget_items bi
    JOIN budgets b ON b.id = bi.budget_id
    WHERE b.customer_id = $1 AND b.status = 'approved' AND bi.consumed_quantity < bi.quantity
    ORDER BY b.created_at ASC, bi.created_at ASC
";
