use serde::Serialize;
use sqlx::{PgConnection, PgPool};

use crate::error::{validation, AppError, AppResult};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i64,
    pub email: String,
    pub name: Option<String>,
}

const COLS: &str = "id, email, name";

/// Inserts `emails` only when there are no users yet. Returns how many were added.
pub async fn seed_initial(pool: &PgPool, emails: &[String]) -> AppResult<u64> {
    let mut tx = pool.begin().await?;
    sqlx::query("LOCK TABLE users IN EXCLUSIVE MODE")
        .execute(&mut *tx)
        .await?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&mut *tx)
        .await?;
    if count > 0 {
        return Ok(0);
    }
    let mut added = 0;
    for email in emails {
        let email = normalize_email(email)?;
        added += sqlx::query("INSERT INTO users (email) VALUES ($1) ON CONFLICT DO NOTHING")
            .bind(email)
            .execute(&mut *tx)
            .await?
            .rows_affected();
    }
    tx.commit().await?;
    Ok(added)
}

pub fn normalize_email(email: &str) -> AppResult<String> {
    let e = email.trim().to_lowercase();
    let valid = e.len() <= 254
        && e.split_once('@')
            .is_some_and(|(l, d)| !l.is_empty() && d.contains('.') && !d.starts_with('.'));
    if !valid {
        return Err(validation("Format email tidak valid"));
    }
    Ok(e)
}

pub async fn get(pool: &PgPool, id: i64) -> AppResult<User> {
    Ok(
        sqlx::query_as(&format!("SELECT {COLS} FROM users WHERE id = $1"))
            .bind(id)
            .fetch_one(pool)
            .await?,
    )
}

pub async fn find_by_email(pool: &PgPool, email: &str) -> AppResult<Option<User>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {COLS} FROM users WHERE lower(email) = lower($1)"
    ))
    .bind(email.trim())
    .fetch_optional(pool)
    .await?)
}

/// Fills `name` the first time it is known.
pub async fn fill_name(pool: &PgPool, id: i64, name: &str) -> AppResult<()> {
    sqlx::query("UPDATE users SET name = $2 WHERE id = $1 AND name IS NULL")
        .bind(id)
        .bind(name)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list(pool: &PgPool) -> AppResult<Vec<User>> {
    Ok(
        sqlx::query_as(&format!("SELECT {COLS} FROM users ORDER BY id"))
            .fetch_all(pool)
            .await?,
    )
}

pub async fn create(conn: &mut PgConnection, email: &str) -> AppResult<User> {
    let email = normalize_email(email)?;
    sqlx::query_as(&format!(
        "INSERT INTO users (email) VALUES ($1) ON CONFLICT DO NOTHING RETURNING {COLS}"
    ))
    .bind(email)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| validation("Email sudah terdaftar"))
}

/// Deletes user `id`. Returns the deleted row.
pub async fn delete(conn: &mut PgConnection, id: i64, acting_user: i64) -> AppResult<User> {
    if id == acting_user {
        return Err(validation("Tidak bisa menghapus akun sendiri"));
    }
    sqlx::query_as(&format!("DELETE FROM users WHERE id = $1 RETURNING {COLS}"))
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(AppError::NotFound)
}
