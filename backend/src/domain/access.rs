//! Who may change what. Admin: everything. Staf: may add data and see everything, but may only
//! change or delete rows they created themselves within the last [`EDIT_WINDOW_HOURS`] hours.
//! Managing users and settings is for admins only.

use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgConnection;

use crate::{
    domain::users::User,
    error::{AppError, AppResult},
};

/// Who added a row and when, so the app can tell staf which rows they may still change.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    pub created_by: Option<i64>,
    pub created_at: DateTime<Utc>,
}

pub const EDIT_WINDOW_HOURS: i32 = 24;

const LOCKED: &str = "Data ini sudah terkunci. Staf hanya bisa mengubah atau menghapus data \
     yang diinput sendiri dalam 24 jam. Minta Admin untuk mengubahnya";

/// Tables whose rows carry `created_by` and `created_at`.
#[derive(Debug, Clone, Copy)]
pub enum Table {
    Vehicles,
    Maintenances,
    MaintenancePhotos,
    VehicleTaxes,
    OperationalTrips,
    Customers,
    CustomerDeposits,
    Orders,
    Receipts,
    ReceiptPhotos,
    Payments,
    Expenses,
}

impl Table {
    fn name(self) -> &'static str {
        match self {
            Table::Vehicles => "vehicles",
            Table::Maintenances => "maintenances",
            Table::MaintenancePhotos => "maintenance_photos",
            Table::VehicleTaxes => "vehicle_taxes",
            Table::OperationalTrips => "operational_trips",
            Table::Customers => "customers",
            Table::CustomerDeposits => "customer_deposits",
            Table::Orders => "delivery_orders",
            Table::Receipts => "receipts",
            Table::ReceiptPhotos => "receipt_photos",
            Table::Payments => "payments",
            Table::Expenses => "expenses",
        }
    }
}

/// 403 unless `user` is an admin.
pub fn require_admin(user: &User) -> AppResult<()> {
    if user.is_admin() {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "Hanya Admin yang bisa melakukan ini".to_string(),
        ))
    }
}

/// 403 unless `user` may change or delete row `id` of `table`; 404 when the row is missing.
pub async fn check_edit(
    conn: &mut PgConnection,
    user: &User,
    table: Table,
    id: i64,
) -> AppResult<()> {
    if user.is_admin() {
        return Ok(());
    }
    let own_recent: Option<bool> = sqlx::query_scalar(&format!(
        "SELECT COALESCE(created_by = $2 AND created_at > now() - make_interval(hours => $3), false) \
         FROM {} WHERE id = $1",
        table.name()
    ))
    .bind(id)
    .bind(user.id)
    .bind(EDIT_WINDOW_HOURS)
    .fetch_optional(conn)
    .await?;
    match own_recent {
        None => Err(AppError::NotFound),
        Some(true) => Ok(()),
        Some(false) => Err(AppError::Forbidden(LOCKED.to_string())),
    }
}

/// [`check_edit`] for the receipt of DO `do_id`. No receipt yet: recording one is input, allowed.
pub async fn check_receipt_edit(conn: &mut PgConnection, user: &User, do_id: i64) -> AppResult<()> {
    let id: Option<i64> = sqlx::query_scalar("SELECT id FROM receipts WHERE do_id = $1")
        .bind(do_id)
        .fetch_optional(&mut *conn)
        .await?;
    match id {
        Some(id) => check_edit(conn, user, Table::Receipts, id).await,
        None => Ok(()),
    }
}
