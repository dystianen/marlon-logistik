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
