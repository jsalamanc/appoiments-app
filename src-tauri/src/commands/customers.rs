use serde::{Deserialize, Serialize};
use tauri::State;

use crate::app_db::AppDb;
use crate::audit;
use crate::error::AppResult;
use crate::models::customer::Customer;
use crate::repositories::customers as repo;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct ListCustomersResult {
    pub items: Vec<Customer>,
    pub total: i64,
    pub page: i64,
    pub total_pages: i64,
    pub page_size: i64,
    pub q: String,
}

#[tauri::command]
pub async fn list_customers(
    state: State<'_, AppState>,
    page: Option<i64>,
    page_size: Option<i64>,
    q: Option<String>,
) -> AppResult<ListCustomersResult> {
    state.require_user()?;
    match &state.db {
        AppDb::Sqlite(_) => {
            state
                .db
                .with_sqlite(move |conn| repo::list(conn, page, page_size, q))
                .await
        }
        AppDb::Postgres(pool) => repo::postgres::list(pool, page, page_size, q).await,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CustomerRef {
    pub id: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub document: String,
}

#[derive(Debug, Serialize)]
pub struct SaleItemRow {
    pub id: String,
    pub sale_id: String,
    pub item_type: String,
    pub product_id: Option<String>,
    pub service_id: Option<String>,
    pub package_id: Option<String>,
    pub name_snapshot: String,
    pub unit_price: i64,
    pub quantity: i64,
    pub line_total: i64,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct SaleWithDetails {
    pub id: String,
    pub customer_id: String,
    pub appointment_id: Option<String>,
    pub payment_method: String,
    pub total: i64,
    pub sold_at: String,
    pub created_at: String,
    pub customers: CustomerRef,
    pub sale_items: Vec<SaleItemRow>,
}

#[derive(Debug, Serialize)]
pub struct EmployeeRef {
    pub id: String,
    pub name: String,
    pub color: String,
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct ServiceRef {
    pub id: String,
    pub name: String,
    pub price: i64,
    pub duration_minutes: i64,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct AppointmentWithDetails {
    pub id: String,
    pub employee_id: String,
    pub customer_id: String,
    pub service_id: Option<String>,
    pub service_name_snapshot: String,
    pub starts_at: String,
    pub ends_at: String,
    pub status: String,
    pub notes: Option<String>,
    pub sale_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub employees: EmployeeRef,
    pub customers: CustomerRef,
    pub services: Option<ServiceRef>,
}

#[derive(Debug, Serialize)]
pub struct CustomerDetail {
    pub customer: Customer,
    pub sales: Vec<SaleWithDetails>,
    pub appointments: Vec<AppointmentWithDetails>,
}

#[tauri::command]
pub async fn get_customer_detail(
    state: State<'_, AppState>,
    id: String,
) -> AppResult<Option<CustomerDetail>> {
    state.require_user()?;
    let result = match &state.db {
        AppDb::Sqlite(_) => state.db.with_sqlite(move |conn| repo::get_detail(conn, id)).await,
        AppDb::Postgres(pool) => repo::postgres::get_detail(pool, id).await,
    };
    if let Err(e) = &result {
        eprintln!("[DEBUG get_customer_detail] {e:?}");
    }
    result
}

#[derive(Debug, Deserialize)]
pub struct CustomerInput {
    pub name: String,
    pub phone: String,
    pub email: Option<String>,
    pub document: Option<String>,
    pub birth_date: Option<String>,
    pub sex: Option<String>,
    pub address: Option<String>,
}

#[tauri::command]
pub async fn create_customer(
    state: State<'_, AppState>,
    input: CustomerInput,
) -> AppResult<Customer> {
    let actor = state.require_user()?;
    let tracker = audit::Tracker::start(&state.db, &actor, "customer.create", "customers", None, &[]).await;
    let result = match &state.db {
        AppDb::Sqlite(_) => state.db.with_sqlite(move |conn| repo::create(conn, input)).await,
        AppDb::Postgres(pool) => repo::postgres::create(pool, input).await,
    }?;
    tracker.finish_created("Creó cliente", &result.id).await;
    Ok(result)
}

#[tauri::command]
pub async fn update_customer(
    state: State<'_, AppState>,
    id: String,
    input: CustomerInput,
) -> AppResult<Customer> {
    let actor = state.require_user()?;
    let tracker = audit::Tracker::start(&state.db, &actor, "customer.update", "customers", Some(&id), &[]).await;
    let result = match &state.db {
        AppDb::Sqlite(_) => {
            state
                .db
                .with_sqlite(move |conn| repo::update(conn, id, input))
                .await
        }
        AppDb::Postgres(pool) => repo::postgres::update(pool, id, input).await,
    }?;
    tracker.finish("Actualizó cliente").await;
    Ok(result)
}

#[tauri::command]
pub async fn find_customer_by_document(
    state: State<'_, AppState>,
    document: String,
) -> AppResult<Option<Customer>> {
    state.require_user()?;
    match &state.db {
        AppDb::Sqlite(_) => {
            state
                .db
                .with_sqlite(move |conn| repo::find_by_document(conn, document))
                .await
        }
        AppDb::Postgres(pool) => repo::postgres::find_by_document(pool, document).await,
    }
}

#[tauri::command]
pub async fn find_customer_by_email(
    state: State<'_, AppState>,
    email: String,
) -> AppResult<Option<Customer>> {
    state.require_user()?;
    match &state.db {
        AppDb::Sqlite(_) => {
            state
                .db
                .with_sqlite(move |conn| repo::find_by_email(conn, email))
                .await
        }
        AppDb::Postgres(pool) => repo::postgres::find_by_email(pool, email).await,
    }
}

#[tauri::command]
pub async fn find_customer_by_id(
    state: State<'_, AppState>,
    id: String,
) -> AppResult<Option<Customer>> {
    state.require_user()?;
    match &state.db {
        AppDb::Sqlite(_) => state.db.with_sqlite(move |conn| repo::find_by_id(conn, id)).await,
        AppDb::Postgres(pool) => repo::postgres::find_by_id(pool, id).await,
    }
}
