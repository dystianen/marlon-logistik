use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};

use crate::error::{clean, required, unique_as, validation, AppError, AppResult};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Vehicle {
    pub id: i64,
    pub plate: String,
    pub kind: Option<String>,
    pub year: Option<i16>,
    pub notes: Option<String>,
    pub active: bool,
    /// `lintas` (hauls DOs) or `operasional` (never used on a DO).
    pub category: String,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub meta: crate::domain::access::Meta,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleInput {
    pub plate: String,
    pub kind: Option<String>,
    pub year: Option<i16>,
    pub notes: Option<String>,
    pub active: Option<bool>,
    /// Defaults to `lintas`.
    pub category: Option<String>,
}

const COLS: &str = "id, plate, kind, year, notes, active, category, created_by, created_at";
pub const CATEGORIES: [&str; 2] = ["lintas", "operasional"];
const DUP: &str = "Plat nomor sudah terdaftar";

/// The validated category, or `None` when not given.
fn category(input: &VehicleInput) -> AppResult<Option<String>> {
    match input.category.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(c) if CATEGORIES.contains(&c) => Ok(Some(c.to_string())),
        Some(_) => Err(validation("Tipe armada tidak valid")),
    }
}

fn normalize_plate(p: &str) -> AppResult<String> {
    let p = required(p, "Plat nomor wajib diisi")?;
    Ok(p.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_uppercase())
}

pub async fn list(pool: &PgPool, active: Option<bool>) -> AppResult<Vec<Vehicle>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {COLS} FROM vehicles WHERE ($1::bool IS NULL OR active = $1) ORDER BY active DESC, plate"
    ))
    .bind(active)
    .fetch_all(pool)
    .await?)
}

pub async fn get(conn: &mut PgConnection, id: i64) -> AppResult<Vehicle> {
    Ok(
        sqlx::query_as(&format!("SELECT {COLS} FROM vehicles WHERE id = $1"))
            .bind(id)
            .fetch_one(conn)
            .await?,
    )
}

pub async fn create(conn: &mut PgConnection, user: i64, input: VehicleInput) -> AppResult<Vehicle> {
    let category = category(&input)?.unwrap_or_else(|| "lintas".to_string());
    sqlx::query_as(&format!(
        "INSERT INTO vehicles (plate, kind, year, notes, active, category, created_by, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $7, $6, $6) RETURNING {COLS}"
    ))
    .bind(normalize_plate(&input.plate)?)
    .bind(clean(input.kind))
    .bind(input.year)
    .bind(clean(input.notes))
    .bind(input.active.unwrap_or(true))
    .bind(user)
    .bind(category)
    .fetch_one(conn)
    .await
    .map_err(unique_as(DUP))
}

pub async fn update(
    conn: &mut PgConnection,
    user: i64,
    id: i64,
    input: VehicleInput,
) -> AppResult<Vehicle> {
    // Not given: keep the current category.
    let category = category(&input)?;
    if category.as_deref() == Some("operasional") {
        let has_orders: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM delivery_orders WHERE vehicle_id = $1)",
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
        if has_orders {
            return Err(validation(
                "Kendaraan ini sudah punya DO, jadi tidak bisa diubah menjadi operasional",
            ));
        }
    }
    if category.as_deref() == Some("lintas") {
        let has_trips: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM operational_trips WHERE vehicle_id = $1)",
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
        if has_trips {
            return Err(validation(
                "Kendaraan ini sudah punya catatan uang jalan operasional, jadi tidak bisa diubah menjadi lintas",
            ));
        }
    }
    sqlx::query_as(&format!(
        "UPDATE vehicles SET plate = $2, kind = $3, year = $4, notes = $5, active = $6, \
         category = COALESCE($8, category), updated_by = $7, updated_at = now() WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .bind(normalize_plate(&input.plate)?)
    .bind(clean(input.kind))
    .bind(input.year)
    .bind(clean(input.notes))
    .bind(input.active.unwrap_or(true))
    .bind(user)
    .bind(category)
    .fetch_optional(conn)
    .await
    .map_err(unique_as(DUP))?
    .ok_or(AppError::NotFound)
}

pub async fn delete(conn: &mut PgConnection, id: i64) -> AppResult<Vehicle> {
    sqlx::query_as(&format!(
        "DELETE FROM vehicles WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}
