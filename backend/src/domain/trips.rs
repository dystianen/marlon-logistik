//! Uang jalan of operational vehicles: date, destination and amount per trip.
//! Lintas trucks record theirs as the DO's departure cost instead.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::error::{clean, non_negative, required, validation, AppError, AppResult};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Trip {
    pub id: i64,
    pub vehicle_id: i64,
    pub date: NaiveDate,
    pub destination: String,
    pub amount: i64,
    pub notes: Option<String>,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub meta: crate::domain::access::Meta,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TripInput {
    pub date: NaiveDate,
    pub destination: String,
    pub amount: i64,
    pub notes: Option<String>,
}

const COLS: &str = "id, vehicle_id, date, destination, amount, notes, created_by, created_at";

pub async fn for_vehicle(conn: &mut PgConnection, vehicle_id: i64) -> AppResult<Vec<Trip>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {COLS} FROM operational_trips WHERE vehicle_id = $1 ORDER BY date DESC, id DESC"
    ))
    .bind(vehicle_id)
    .fetch_all(conn)
    .await?)
}

pub async fn get(conn: &mut PgConnection, id: i64) -> AppResult<Trip> {
    Ok(sqlx::query_as(&format!(
        "SELECT {COLS} FROM operational_trips WHERE id = $1"
    ))
    .bind(id)
    .fetch_one(conn)
    .await?)
}

pub async fn create(
    conn: &mut PgConnection,
    user: i64,
    vehicle_id: i64,
    input: TripInput,
) -> AppResult<Trip> {
    let destination = required(&input.destination, "Tujuan wajib diisi")?;
    let amount = non_negative(input.amount, "Uang jalan")?;
    let category: Option<String> =
        sqlx::query_scalar("SELECT category FROM vehicles WHERE id = $1")
            .bind(vehicle_id)
            .fetch_optional(&mut *conn)
            .await?;
    match category.as_deref() {
        None => return Err(AppError::NotFound),
        Some("operasional") => {}
        Some(_) => {
            return Err(validation(
                "Uang jalan hanya untuk kendaraan operasional. Truk lintas mencatatnya sebagai modal berangkat di DO",
            ))
        }
    }
    Ok(sqlx::query_as(&format!(
        "INSERT INTO operational_trips (vehicle_id, date, destination, amount, notes, created_by, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $6) RETURNING {COLS}"
    ))
    .bind(vehicle_id)
    .bind(input.date)
    .bind(destination)
    .bind(amount)
    .bind(clean(input.notes))
    .bind(user)
    .fetch_one(conn)
    .await?)
}

pub async fn update(
    conn: &mut PgConnection,
    user: i64,
    id: i64,
    input: TripInput,
) -> AppResult<Trip> {
    let destination = required(&input.destination, "Tujuan wajib diisi")?;
    let amount = non_negative(input.amount, "Uang jalan")?;
    sqlx::query_as(&format!(
        "UPDATE operational_trips SET date = $2, destination = $3, amount = $4, notes = $5, \
         updated_by = $6, updated_at = now() WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .bind(input.date)
    .bind(destination)
    .bind(amount)
    .bind(clean(input.notes))
    .bind(user)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}

pub async fn delete(conn: &mut PgConnection, id: i64) -> AppResult<Trip> {
    sqlx::query_as(&format!(
        "DELETE FROM operational_trips WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}
