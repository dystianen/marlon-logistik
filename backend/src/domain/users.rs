use serde::Serialize;
use sqlx::{PgConnection, PgPool};

use crate::error::{validation, AppError, AppResult};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i64,
    pub email: String,
    pub name: Option<String>,
    /// `admin` or `staf`.
    pub role: String,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == ROLE_ADMIN
    }
}

pub const ROLE_ADMIN: &str = "admin";
pub const ROLES: [&str; 2] = [ROLE_ADMIN, "staf"];

/// The validated role.
pub fn parse_role(role: &str) -> AppResult<&'static str> {
    ROLES
        .into_iter()
        .find(|r| *r == role.trim())
        .ok_or_else(|| validation("Tipe user tidak valid"))
}

const COLS: &str = "id, email, name, role";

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

/// [`get`] inside a transaction.
pub async fn get_in(conn: &mut PgConnection, id: i64) -> AppResult<User> {
    Ok(
        sqlx::query_as(&format!("SELECT {COLS} FROM users WHERE id = $1"))
            .bind(id)
            .fetch_one(conn)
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

/// The user with `email` and their password hash (`None` = no password yet).
pub async fn find_for_login(
    pool: &PgPool,
    email: &str,
) -> AppResult<Option<(User, Option<String>)>> {
    #[derive(sqlx::FromRow)]
    struct Row {
        id: i64,
        email: String,
        name: Option<String>,
        role: String,
        password_hash: Option<String>,
    }
    let row: Option<Row> = sqlx::query_as(
        "SELECT id, email, name, role, password_hash FROM users WHERE lower(email) = lower($1)",
    )
    .bind(email.trim())
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|r| {
        (
            User {
                id: r.id,
                email: r.email,
                name: r.name,
                role: r.role,
            },
            r.password_hash,
        )
    }))
}

/// Stores a new password hash for user `id`.
pub async fn set_password_hash(conn: &mut PgConnection, id: i64, hash: &str) -> AppResult<User> {
    sqlx::query_as(&format!(
        "UPDATE users SET password_hash = $2 WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .bind(hash)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}

/// Gives `password` to every user without one. Returns how many were updated.
pub async fn set_missing_passwords(pool: &PgPool, password: &str) -> AppResult<u64> {
    if count_without_password(pool).await? == 0 {
        return Ok(0);
    }
    let hash = crate::password::hash(password).await?;
    Ok(
        sqlx::query("UPDATE users SET password_hash = $1 WHERE password_hash IS NULL")
            .bind(hash)
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

pub async fn count_without_password(pool: &PgPool) -> AppResult<i64> {
    Ok(
        sqlx::query_scalar("SELECT count(*) FROM users WHERE password_hash IS NULL")
            .fetch_one(pool)
            .await?,
    )
}

pub async fn list(pool: &PgPool) -> AppResult<Vec<User>> {
    Ok(
        sqlx::query_as(&format!("SELECT {COLS} FROM users ORDER BY id"))
            .fetch_all(pool)
            .await?,
    )
}

/// Adds a user. `password_hash` comes from `crate::password::hash`.
pub async fn create(
    conn: &mut PgConnection,
    email: &str,
    name: Option<&str>,
    role: &str,
    password_hash: &str,
) -> AppResult<User> {
    let email = normalize_email(email)?;
    let name = name.map(str::trim).filter(|n| !n.is_empty());
    let role = parse_role(role)?;
    sqlx::query_as(&format!(
        "INSERT INTO users (email, name, role, password_hash) VALUES ($1, $2, $3, $4) \
         ON CONFLICT DO NOTHING RETURNING {COLS}"
    ))
    .bind(email)
    .bind(name)
    .bind(role)
    .bind(password_hash)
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

/// Changes the role of user `id`. Nobody changes their own role, so at least one admin
/// (the one acting) always remains.
pub async fn set_role(
    conn: &mut PgConnection,
    id: i64,
    role: &str,
    acting_user: i64,
) -> AppResult<User> {
    if id == acting_user {
        return Err(validation("Tidak bisa mengubah tipe akun sendiri"));
    }
    let role = parse_role(role)?;
    sqlx::query_as(&format!(
        "UPDATE users SET role = $2 WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .bind(role)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}
