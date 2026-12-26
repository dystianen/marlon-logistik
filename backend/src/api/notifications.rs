use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

use super::extract::{ApiQuery, CurrentUser};
use crate::{
    domain::notifications::{self, NotificationPage},
    error::AppResult,
    state::AppState,
};

#[derive(Deserialize)]
pub struct ListQuery {
    before: Option<i64>,
    limit: Option<i64>,
}

pub async fn list(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    ApiQuery(q): ApiQuery<ListQuery>,
) -> AppResult<Json<NotificationPage>> {
    Ok(Json(
        notifications::list(&state.pool, me.id, q.before, q.limit).await?,
    ))
}

pub async fn read(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    notifications::mark_read(&state.pool, me.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn read_all(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
) -> AppResult<Json<Value>> {
    let updated = notifications::mark_all_read(&state.pool, me.id).await?;
    Ok(Json(json!({ "updated": updated })))
}
