use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};

use crate::error::{clean, required, unique_as, AppError, AppResult};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    /// Deposits minus order payments taken from them.
    pub deposit_balance: i64,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub meta: crate::domain::access::Meta,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerInput {
    pub name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
}

const COLS: &str = "id, name, phone, address, created_by, created_at, \
    ((SELECT COALESCE(SUM(d.amount), 0) FROM customer_deposits d WHERE d.customer_id = customers.id) \
     - (SELECT COALESCE(SUM(p.amount), 0) FROM payments p JOIN delivery_orders o ON o.id = p.do_id \
        WHERE p.method = 'deposit' AND o.customer_id = customers.id))::bigint AS deposit_balance";
const DUP: &str = "Nama customer sudah terdaftar";

fn clean_name(name: &str) -> AppResult<String> {
    let n = required(name, "Nama customer wajib diisi")?;
    Ok(n.split_whitespace().collect::<Vec<_>>().join(" "))
}

pub async fn list(pool: &PgPool, q: Option<&str>) -> AppResult<Vec<Customer>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {COLS} FROM customers WHERE ($1::text IS NULL OR name ILIKE '%' || $1 || '%') ORDER BY lower(name)"
    ))
    .bind(q.map(str::trim).filter(|s| !s.is_empty()))
    .fetch_all(pool)
    .await?)
}

pub async fn get(conn: &mut PgConnection, id: i64) -> AppResult<Customer> {
    Ok(
        sqlx::query_as(&format!("SELECT {COLS} FROM customers WHERE id = $1"))
            .bind(id)
            .fetch_one(conn)
            .await?,
    )
}

pub async fn create(
    conn: &mut PgConnection,
    user: i64,
    input: CustomerInput,
) -> AppResult<Customer> {
    sqlx::query_as(&format!(
        "INSERT INTO customers (name, phone, address, created_by, updated_by) \
         VALUES ($1, $2, $3, $4, $4) RETURNING {COLS}"
    ))
    .bind(clean_name(&input.name)?)
    .bind(clean(input.phone))
    .bind(clean(input.address))
    .bind(user)
    .fetch_one(conn)
    .await
    .map_err(unique_as(DUP))
}

/// The customer named `name` (case-insensitive), created when missing.
/// Returns the customer and whether it was created.
pub async fn find_or_create(
    conn: &mut PgConnection,
    user: i64,
    name: &str,
) -> AppResult<(Customer, bool)> {
    let name = clean_name(name)?;
    let inserted: Option<Customer> = sqlx::query_as(&format!(
        "INSERT INTO customers (name, created_by, updated_by) VALUES ($1, $2, $2) \
         ON CONFLICT DO NOTHING RETURNING {COLS}"
    ))
    .bind(&name)
    .bind(user)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(c) = inserted {
        return Ok((c, true));
    }
    let existing = sqlx::query_as(&format!(
        "SELECT {COLS} FROM customers WHERE lower(name) = lower($1)"
    ))
    .bind(&name)
    .fetch_one(conn)
    .await?;
    Ok((existing, false))
}

pub async fn update(
    conn: &mut PgConnection,
    user: i64,
    id: i64,
    input: CustomerInput,
) -> AppResult<Customer> {
    sqlx::query_as(&format!(
        "UPDATE customers SET name = $2, phone = $3, address = $4, updated_by = $5, updated_at = now() \
         WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .bind(clean_name(&input.name)?)
    .bind(clean(input.phone))
    .bind(clean(input.address))
    .bind(user)
    .fetch_optional(conn)
    .await
    .map_err(unique_as(DUP))?
    .ok_or(AppError::NotFound)
}

pub async fn delete(conn: &mut PgConnection, id: i64) -> AppResult<Customer> {
    sqlx::query_as(&format!(
        "DELETE FROM customers WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}
