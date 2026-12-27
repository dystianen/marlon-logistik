use chrono::{Months, NaiveDate};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};

use crate::error::{non_negative, AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaxKind {
    #[serde(rename = "stnk_tahunan")]
    StnkTahunan,
    #[serde(rename = "stnk_5_tahunan")]
    Stnk5Tahunan,
    #[serde(rename = "kir")]
    Kir,
    #[serde(rename = "lainnya")]
    Lainnya,
}

impl TaxKind {
    pub fn as_str(self) -> &'static str {
        match self {
            TaxKind::StnkTahunan => "stnk_tahunan",
            TaxKind::Stnk5Tahunan => "stnk_5_tahunan",
            TaxKind::Kir => "kir",
            TaxKind::Lainnya => "lainnya",
        }
    }

    pub fn parse(s: &str) -> Option<TaxKind> {
        [
            TaxKind::StnkTahunan,
            TaxKind::Stnk5Tahunan,
            TaxKind::Kir,
            TaxKind::Lainnya,
        ]
        .into_iter()
        .find(|k| k.as_str() == s)
    }
}

/// The due date of the next period after `due`.
pub fn next_due(kind: TaxKind, due: NaiveDate) -> NaiveDate {
    let months = match kind {
        TaxKind::StnkTahunan | TaxKind::Lainnya => 12,
        TaxKind::Stnk5Tahunan => 60,
        TaxKind::Kir => 6,
    };
    due.checked_add_months(Months::new(months)).unwrap_or(due)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tax {
    pub id: i64,
    pub vehicle_id: i64,
    pub kind: TaxKind,
    pub due_date: NaiveDate,
    pub paid_date: Option<NaiveDate>,
    pub cost: i64,
    #[serde(flatten)]
    pub meta: crate::domain::access::Meta,
}

#[derive(sqlx::FromRow)]
struct TaxRow {
    id: i64,
    vehicle_id: i64,
    kind: String,
    due_date: NaiveDate,
    paid_date: Option<NaiveDate>,
    cost: i64,
    #[sqlx(flatten)]
    meta: crate::domain::access::Meta,
}

impl From<TaxRow> for Tax {
    fn from(r: TaxRow) -> Tax {
        Tax {
            id: r.id,
            vehicle_id: r.vehicle_id,
            kind: TaxKind::parse(&r.kind).unwrap_or(TaxKind::Lainnya),
            due_date: r.due_date,
            paid_date: r.paid_date,
            cost: r.cost,
            meta: r.meta,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxInput {
    pub kind: TaxKind,
    pub due_date: NaiveDate,
    pub paid_date: Option<NaiveDate>,
    #[serde(default)]
    pub cost: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PayInput {
    pub paid_date: NaiveDate,
    pub cost: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DueTax {
    pub id: i64,
    pub kind: TaxKind,
    pub due_date: NaiveDate,
    pub days_left: i64,
    pub vehicle: VehicleRef,
}

#[derive(Debug, Serialize, Clone)]
pub struct VehicleRef {
    pub id: i64,
    pub plate: String,
}

const COLS: &str = "id, vehicle_id, kind, due_date, paid_date, cost, created_by, created_at";

pub async fn for_vehicle(conn: &mut PgConnection, vehicle_id: i64) -> AppResult<Vec<Tax>> {
    let rows: Vec<TaxRow> = sqlx::query_as(&format!(
        "SELECT {COLS} FROM vehicle_taxes WHERE vehicle_id = $1 ORDER BY due_date DESC, id DESC"
    ))
    .bind(vehicle_id)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(Tax::from).collect())
}

pub async fn get(conn: &mut PgConnection, id: i64) -> AppResult<Tax> {
    let row: TaxRow = sqlx::query_as(&format!("SELECT {COLS} FROM vehicle_taxes WHERE id = $1"))
        .bind(id)
        .fetch_one(conn)
        .await?;
    Ok(row.into())
}

pub async fn create(
    conn: &mut PgConnection,
    user: i64,
    vehicle_id: i64,
    input: TaxInput,
) -> AppResult<Tax> {
    let cost = non_negative(input.cost, "Biaya")?;
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM vehicles WHERE id = $1)")
        .bind(vehicle_id)
        .fetch_one(&mut *conn)
        .await?;
    if !exists {
        return Err(AppError::NotFound);
    }
    let row: TaxRow = sqlx::query_as(&format!(
        "INSERT INTO vehicle_taxes (vehicle_id, kind, due_date, paid_date, cost, created_by, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $6) RETURNING {COLS}"
    ))
    .bind(vehicle_id)
    .bind(input.kind.as_str())
    .bind(input.due_date)
    .bind(input.paid_date)
    .bind(cost)
    .bind(user)
    .fetch_one(conn)
    .await?;
    Ok(row.into())
}

pub async fn update(
    conn: &mut PgConnection,
    user: i64,
    id: i64,
    input: TaxInput,
) -> AppResult<Tax> {
    let cost = non_negative(input.cost, "Biaya")?;
    let row: TaxRow = sqlx::query_as(&format!(
        "UPDATE vehicle_taxes SET kind = $2, due_date = $3, paid_date = $4, cost = $5, \
         updated_by = $6, updated_at = now() WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .bind(input.kind.as_str())
    .bind(input.due_date)
    .bind(input.paid_date)
    .bind(cost)
    .bind(user)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(row.into())
}

pub async fn pay(conn: &mut PgConnection, user: i64, id: i64, input: PayInput) -> AppResult<Tax> {
    let cost = non_negative(input.cost, "Biaya")?;
    let row: TaxRow = sqlx::query_as(&format!(
        "UPDATE vehicle_taxes SET paid_date = $2, cost = $3, updated_by = $4, updated_at = now() \
         WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .bind(input.paid_date)
    .bind(cost)
    .bind(user)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(row.into())
}

pub async fn delete(conn: &mut PgConnection, id: i64) -> AppResult<Tax> {
    let row: TaxRow = sqlx::query_as(&format!(
        "DELETE FROM vehicle_taxes WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(row.into())
}

/// Unpaid taxes due within 30 days of `today` (or overdue), soonest first.
pub async fn due(pool: &PgPool, today: NaiveDate, limit: Option<i64>) -> AppResult<Vec<DueTax>> {
    let rows: Vec<(i64, String, NaiveDate, i64, String)> = sqlx::query_as(
        "SELECT t.id, t.kind, t.due_date, v.id, v.plate FROM vehicle_taxes t \
         JOIN vehicles v ON v.id = t.vehicle_id \
         WHERE t.paid_date IS NULL AND t.due_date <= $1::date + 30 \
         ORDER BY t.due_date, t.id LIMIT $2",
    )
    .bind(today)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, kind, due_date, vid, plate)| DueTax {
            id,
            kind: TaxKind::parse(&kind).unwrap_or(TaxKind::Lainnya),
            due_date,
            days_left: (due_date - today).num_days(),
            vehicle: VehicleRef { id: vid, plate },
        })
        .collect())
}
