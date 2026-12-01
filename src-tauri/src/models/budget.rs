use serde::Serialize;

/// Presupuesto (plan de tratamiento). El escritorio nunca crea ni edita uno
/// -- eso vive exclusivamente en la app web -- solo lo lee para ofrecerlo
/// como destino de consumo al completar una cita/venta (ver
/// `repositories::budgets`).
#[derive(Debug, Clone, Serialize)]
pub struct Budget {
    pub id: String,
    pub customer_id: String,
    pub title: String,
    pub notes: Option<String>,
    pub total: i64,
    pub status: String,
    pub expires_after_days: Option<i64>,
    pub last_activity_at: Option<String>,
    pub created_by: Option<String>,
    pub sent_at: Option<String>,
    pub decided_at: Option<String>,
    pub decided_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Budget {
    pub fn from_row(row: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            customer_id: row.get("customer_id")?,
            title: row.get("title")?,
            notes: row.get("notes")?,
            total: row.get("total")?,
            status: row.get("status")?,
            expires_after_days: row.get("expires_after_days")?,
            last_activity_at: row.get("last_activity_at")?,
            created_by: row.get("created_by")?,
            sent_at: row.get("sent_at")?,
            decided_at: row.get("decided_at")?,
            decided_by: row.get("decided_by")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
        })
    }

    pub fn from_pg_row(row: &sqlx::postgres::PgRow) -> crate::error::AppResult<Self> {
        use sqlx::Row;
        let last_activity_at: Option<time::OffsetDateTime> = row.try_get("last_activity_at")?;
        let sent_at: Option<time::OffsetDateTime> = row.try_get("sent_at")?;
        let decided_at: Option<time::OffsetDateTime> = row.try_get("decided_at")?;
        let created_at: time::OffsetDateTime = row.try_get("created_at")?;
        let updated_at: time::OffsetDateTime = row.try_get("updated_at")?;
        Ok(Self {
            id: row.try_get("id")?,
            customer_id: row.try_get("customer_id")?,
            title: row.try_get("title")?,
            notes: row.try_get("notes")?,
            total: row.try_get("total")?,
            status: row.try_get("status")?,
            expires_after_days: row.try_get("expires_after_days")?,
            last_activity_at: last_activity_at.map(crate::db::format_pg_timestamp),
            created_by: row.try_get("created_by")?,
            sent_at: sent_at.map(crate::db::format_pg_timestamp),
            decided_at: decided_at.map(crate::db::format_pg_timestamp),
            decided_by: row.try_get("decided_by")?,
            created_at: crate::db::format_pg_timestamp(created_at),
            updated_at: crate::db::format_pg_timestamp(updated_at),
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct BudgetItem {
    pub id: String,
    pub budget_id: String,
    pub item_type: String,
    pub product_id: Option<String>,
    pub service_id: Option<String>,
    pub package_id: Option<String>,
    pub name: String,
    pub unit_price: i64,
    pub quantity: i64,
    pub consumed_quantity: i64,
    pub line_total: i64,
    pub created_at: String,
}

impl BudgetItem {
    pub fn from_row(row: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            budget_id: row.get("budget_id")?,
            item_type: row.get("item_type")?,
            product_id: row.get("product_id")?,
            service_id: row.get("service_id")?,
            package_id: row.get("package_id")?,
            name: row.get("name")?,
            unit_price: row.get("unit_price")?,
            quantity: row.get("quantity")?,
            consumed_quantity: row.get("consumed_quantity")?,
            line_total: row.get("line_total")?,
            created_at: row.get("created_at")?,
        })
    }

    pub fn from_pg_row(row: &sqlx::postgres::PgRow) -> crate::error::AppResult<Self> {
        use sqlx::Row;
        let created_at: time::OffsetDateTime = row.try_get("created_at")?;
        Ok(Self {
            id: row.try_get("id")?,
            budget_id: row.try_get("budget_id")?,
            item_type: row.try_get("item_type")?,
            product_id: row.try_get("product_id")?,
            service_id: row.try_get("service_id")?,
            package_id: row.try_get("package_id")?,
            name: row.try_get("name")?,
            unit_price: row.try_get("unit_price")?,
            quantity: row.try_get("quantity")?,
            consumed_quantity: row.try_get("consumed_quantity")?,
            line_total: row.try_get("line_total")?,
            created_at: crate::db::format_pg_timestamp(created_at),
        })
    }
}

/// Presupuesto + sus ítems, para mostrar el detalle completo en el cliente
/// (ver `commands::budgets::list_customer_budgets`) -- a diferencia de
/// `BudgetItemOption`, que es solo la forma aplanada para el selector de
/// consumo, esto trae cualquier presupuesto sin importar su estado.
#[derive(Debug, Clone, Serialize)]
pub struct BudgetWithItems {
    #[serde(flatten)]
    pub budget: Budget,
    pub items: Vec<BudgetItem>,
}

/// Fila de solo lectura para el selector "¿esta cita consume un presupuesto?"
/// del escritorio (ver `commands::budgets::list_customer_active_budget_items`).
/// No es una vista 1:1 de una tabla, así que no tiene `from_row`/`from_pg_row`
/// propios -- cada backend arma esta forma con los nombres de columna exactos
/// del `SELECT ... AS` en `repositories::budgets`.
#[derive(Debug, Clone, Serialize)]
pub struct BudgetItemOption {
    pub budget_id: String,
    pub budget_title: String,
    pub item_id: String,
    pub item_name: String,
    pub unit_price: i64,
    pub remaining_quantity: i64,
}
