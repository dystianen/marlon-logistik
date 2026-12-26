use serde::Serialize;
use serde_json::Value;
use sqlx::PgConnection;

use crate::error::{AppError, AppResult};

/// Records one change. Call inside the same transaction as the change.
pub async fn record(
    conn: &mut PgConnection,
    user_id: i64,
    entity: &str,
    entity_id: i64,
    action: &str,
    before: Option<Value>,
    after: Option<Value>,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO audit_log (user_id, entity, entity_id, action, before, after) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(user_id)
    .bind(entity)
    .bind(entity_id)
    .bind(action)
    .bind(before)
    .bind(after)
    .execute(conn)
    .await?;
    Ok(())
}

/// Serializes a value for the audit log.
pub fn snapshot<T: Serialize>(v: &T) -> AppResult<Value> {
    serde_json::to_value(v).map_err(|e| AppError::Internal(e.into()))
}

#[derive(Debug, Clone, Serialize)]
pub struct AuditUser {
    pub id: i64,
    pub email: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEntry {
    pub id: i64,
    pub at: chrono::DateTime<chrono::Utc>,
    pub user: Option<AuditUser>,
    pub entity: String,
    pub entity_id: i64,
    pub action: String,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditFilter {
    pub entity: Option<String>,
    pub entity_id: Option<i64>,
    pub user_id: Option<i64>,
    /// Keyset cursor: only entries with a smaller id.
    pub before: Option<i64>,
    pub limit: Option<i64>,
}

type AuditRow = (
    i64,
    chrono::DateTime<chrono::Utc>,
    Option<i64>,
    Option<String>,
    Option<String>,
    String,
    i64,
    String,
    Option<Value>,
    Option<Value>,
);

/// Newest first, at most 100 per page.
pub async fn list(pool: &sqlx::PgPool, f: &AuditFilter) -> AppResult<Vec<AuditEntry>> {
    let limit = f.limit.unwrap_or(50).clamp(1, 100);
    let rows: Vec<AuditRow> = sqlx::query_as(
        "SELECT a.id, a.at, u.id, u.email, u.name, a.entity, a.entity_id, a.action, a.before, a.after \
         FROM audit_log a LEFT JOIN users u ON u.id = a.user_id \
         WHERE ($1::text IS NULL OR a.entity = $1) AND ($2::bigint IS NULL OR a.entity_id = $2) \
           AND ($3::bigint IS NULL OR a.user_id = $3) AND ($4::bigint IS NULL OR a.id < $4) \
         ORDER BY a.id DESC LIMIT $5",
    )
    .bind(f.entity.as_deref())
    .bind(f.entity_id)
    .bind(f.user_id)
    .bind(f.before)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, at, uid, email, name, entity, entity_id, action, before, after)| AuditEntry {
                id,
                at,
                user: uid
                    .zip(email)
                    .map(|(id, email)| AuditUser { id, email, name }),
                entity,
                entity_id,
                action,
                before,
                after,
            },
        )
        .collect())
}
