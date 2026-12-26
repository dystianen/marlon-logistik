use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{PgConnection, PgPool};

use crate::error::{AppError, AppResult};

/// A notification to create for one or more users.
#[derive(Debug, Clone)]
pub struct NewNotification {
    pub kind: &'static str,
    /// Per-user deduplication key; `None` = always create.
    pub dedupe_key: Option<String>,
    pub title: String,
    pub body: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    pub id: i64,
    pub user_id: i64,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub url: String,
    pub created_at: DateTime<Utc>,
    pub read_at: Option<DateTime<Utc>>,
}

const COLS: &str = "id, user_id, kind, title, body, url, created_at, read_at";

/// Inserts `n` for every recipient; returns only rows actually created
/// (a recipient that already has `dedupe_key` is skipped).
pub async fn create_for(
    conn: &mut PgConnection,
    recipients: &[i64],
    n: &NewNotification,
) -> AppResult<Vec<Notification>> {
    if recipients.is_empty() {
        return Ok(vec![]);
    }
    Ok(sqlx::query_as(&format!(
        "INSERT INTO notifications (user_id, kind, dedupe_key, title, body, url) \
         SELECT u, $2, $3, $4, $5, $6 FROM unnest($1::bigint[]) AS u \
         ON CONFLICT (user_id, dedupe_key) WHERE dedupe_key IS NOT NULL DO NOTHING \
         RETURNING {COLS}"
    ))
    .bind(recipients)
    .bind(n.kind)
    .bind(&n.dedupe_key)
    .bind(&n.title)
    .bind(&n.body)
    .bind(&n.url)
    .fetch_all(conn)
    .await?)
}

/// Every user id except `actor` (all users when `None`).
pub async fn all_users_except(conn: &mut PgConnection, actor: Option<i64>) -> AppResult<Vec<i64>> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM users WHERE ($1::bigint IS NULL OR id <> $1) ORDER BY id",
    )
    .bind(actor)
    .fetch_all(conn)
    .await?)
}

#[derive(Debug, Serialize)]
pub struct NotificationPage {
    pub items: Vec<Notification>,
    pub unread: i64,
}

/// Newest first, keyset paging on `id`.
pub async fn list(
    pool: &PgPool,
    user: i64,
    before: Option<i64>,
    limit: Option<i64>,
) -> AppResult<NotificationPage> {
    let items = sqlx::query_as(&format!(
        "SELECT {COLS} FROM notifications WHERE user_id = $1 AND ($2::bigint IS NULL OR id < $2) \
         ORDER BY id DESC LIMIT $3"
    ))
    .bind(user)
    .bind(before)
    .bind(limit.unwrap_or(30).clamp(1, 100))
    .fetch_all(pool)
    .await?;
    let unread = sqlx::query_scalar(
        "SELECT count(*) FROM notifications WHERE user_id = $1 AND read_at IS NULL",
    )
    .bind(user)
    .fetch_one(pool)
    .await?;
    Ok(NotificationPage { items, unread })
}

pub async fn mark_read(pool: &PgPool, user: i64, id: i64) -> AppResult<()> {
    let found = sqlx::query(
        "UPDATE notifications SET read_at = COALESCE(read_at, now()) WHERE id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(user)
    .execute(pool)
    .await?
    .rows_affected();
    if found == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub async fn mark_all_read(pool: &PgPool, user: i64) -> AppResult<u64> {
    Ok(sqlx::query(
        "UPDATE notifications SET read_at = now() WHERE user_id = $1 AND read_at IS NULL",
    )
    .bind(user)
    .execute(pool)
    .await?
    .rows_affected())
}
