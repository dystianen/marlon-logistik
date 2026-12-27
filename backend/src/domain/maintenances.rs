use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::error::{clean, non_negative, required, AppError, AppResult};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Maintenance {
    pub id: i64,
    pub vehicle_id: i64,
    pub date: NaiveDate,
    pub description: String,
    pub cost: i64,
    pub workshop: Option<String>,
    pub odometer: Option<i32>,
    /// Filled by [`for_vehicle`]; empty elsewhere.
    #[sqlx(skip)]
    pub photos: Vec<crate::domain::receipts::PhotoRef>,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub meta: crate::domain::access::Meta,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceInput {
    pub date: NaiveDate,
    pub description: String,
    pub cost: i64,
    pub workshop: Option<String>,
    pub odometer: Option<i32>,
}

const COLS: &str =
    "id, vehicle_id, date, description, cost, workshop, odometer, created_by, created_at";

pub async fn for_vehicle(conn: &mut PgConnection, vehicle_id: i64) -> AppResult<Vec<Maintenance>> {
    let mut list: Vec<Maintenance> = sqlx::query_as(&format!(
        "SELECT {COLS} FROM maintenances WHERE vehicle_id = $1 ORDER BY date DESC, id DESC"
    ))
    .bind(vehicle_id)
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<i64> = list.iter().map(|m| m.id).collect();
    for (mid, pid) in crate::domain::maintenance_photos::ids_for(conn, &ids).await? {
        if let Some(m) = list.iter_mut().find(|m| m.id == mid) {
            m.photos
                .push(crate::domain::maintenance_photos::photo_ref(pid));
        }
    }
    Ok(list)
}

pub async fn get(conn: &mut PgConnection, id: i64) -> AppResult<Maintenance> {
    Ok(
        sqlx::query_as(&format!("SELECT {COLS} FROM maintenances WHERE id = $1"))
            .bind(id)
            .fetch_one(conn)
            .await?,
    )
}

pub async fn create(
    conn: &mut PgConnection,
    user: i64,
    vehicle_id: i64,
    input: MaintenanceInput,
) -> AppResult<Maintenance> {
    let description = required(&input.description, "Keterangan wajib diisi")?;
    let cost = non_negative(input.cost, "Biaya")?;
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM vehicles WHERE id = $1)")
        .bind(vehicle_id)
        .fetch_one(&mut *conn)
        .await?;
    if !exists {
        return Err(AppError::NotFound);
    }
    Ok(sqlx::query_as(&format!(
        "INSERT INTO maintenances (vehicle_id, date, description, cost, workshop, odometer, created_by, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7) RETURNING {COLS}"
    ))
    .bind(vehicle_id)
    .bind(input.date)
    .bind(description)
    .bind(cost)
    .bind(clean(input.workshop))
    .bind(input.odometer)
    .bind(user)
    .fetch_one(conn)
    .await?)
}

pub async fn update(
    conn: &mut PgConnection,
    user: i64,
    id: i64,
    input: MaintenanceInput,
) -> AppResult<Maintenance> {
    let description = required(&input.description, "Keterangan wajib diisi")?;
    let cost = non_negative(input.cost, "Biaya")?;
    sqlx::query_as(&format!(
        "UPDATE maintenances SET date = $2, description = $3, cost = $4, workshop = $5, odometer = $6, \
         updated_by = $7, updated_at = now() WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .bind(input.date)
    .bind(description)
    .bind(cost)
    .bind(clean(input.workshop))
    .bind(input.odometer)
    .bind(user)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}

pub async fn delete(conn: &mut PgConnection, id: i64) -> AppResult<Maintenance> {
    sqlx::query_as(&format!(
        "DELETE FROM maintenances WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}
