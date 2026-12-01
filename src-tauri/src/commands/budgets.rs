use tauri::State;

use crate::app_db::AppDb;
use crate::error::AppResult;
use crate::models::budget::{BudgetItemOption, BudgetWithItems};
use crate::repositories::budgets as repo;
use crate::state::AppState;

/// Presupuestos activos (aprobados, con saldo pendiente) de un cliente, para
/// el selector "¿esta cita/venta corresponde a un presupuesto?" en el
/// formulario de completar cita (`appointment-form-dialog.tsx`/`sale-form.tsx`).
/// Crear, editar o aprobar presupuestos no es responsabilidad del escritorio
/// -- eso vive en la app web -- esto es puramente de lectura.
#[tauri::command]
pub async fn list_customer_active_budget_items(
    state: State<'_, AppState>,
    customer_id: String,
) -> AppResult<Vec<BudgetItemOption>> {
    state.require_user()?;
    match &state.db {
        AppDb::Sqlite(_) => {
            state
                .db
                .with_sqlite(move |conn| repo::list_customer_active_items(conn, customer_id))
                .await
        }
        AppDb::Postgres(pool) => repo::postgres::list_customer_active_items(pool, customer_id).await,
    }
}

/// Todos los presupuestos de un cliente (cualquier estado), con sus ítems,
/// para la sección "Presupuestos" del detalle de cliente. Mismo alcance de
/// solo lectura que `list_customer_active_budget_items`.
#[tauri::command]
pub async fn list_customer_budgets(
    state: State<'_, AppState>,
    customer_id: String,
) -> AppResult<Vec<BudgetWithItems>> {
    state.require_user()?;
    let result = match &state.db {
        AppDb::Sqlite(_) => {
            state
                .db
                .with_sqlite(move |conn| repo::list_by_customer(conn, customer_id))
                .await
        }
        AppDb::Postgres(pool) => repo::postgres::list_by_customer(pool, customer_id).await,
    };
    if let Err(e) = &result {
        eprintln!("[DEBUG list_customer_budgets] {e:?}");
    }
    result
}
