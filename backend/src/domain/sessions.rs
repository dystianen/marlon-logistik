use sqlx::{PgConnection, PgPool};

use crate::{
    error::AppResult,
    util::{random_token, sha256_hex},
};

const SESSION_TTL_DAYS: i32 = 30;

/// Membuat session baru (TTL 30 hari). Hanya hash token yang disimpan.
pub async fn create(pool: &PgPool, user_id: i64) -> AppResult<String> {
    let token = random_token();
    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, expires_at) \
         VALUES ($1, $2, now() + make_interval(days => $3))",
    )
    .bind(sha256_hex(&token))
    .bind(user_id)
    .bind(SESSION_TTL_DAYS)
    .execute(pool)
    .await?;
    Ok(token)
}

/// User pemilik session; `None` kalau token tidak dikenal atau kedaluwarsa.
pub async fn user_for_token(pool: &PgPool, token: &str) -> AppResult<Option<i64>> {
    let id = sqlx::query_scalar(
        "SELECT user_id FROM sessions WHERE token_hash = $1 AND expires_at > now()",
    )
    .bind(sha256_hex(token))
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

pub async fn delete(pool: &PgPool, token: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
        .bind(sha256_hex(token))
        .execute(pool)
        .await?;
    Ok(())
}

/// Signs user `user_id` out everywhere except the session `keep` (if given).
pub async fn delete_for_user(
    conn: &mut PgConnection,
    user_id: i64,
    keep: Option<&str>,
) -> AppResult<()> {
    sqlx::query("DELETE FROM sessions WHERE user_id = $1 AND token_hash IS DISTINCT FROM $2")
        .bind(user_id)
        .bind(keep.map(sha256_hex))
        .execute(conn)
        .await?;
    Ok(())
}
