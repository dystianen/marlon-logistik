use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{audit, users, users::User},
    error::AppResult,
    state::AppState,
};

pub async fn list(_: CurrentUser, State(state): State<AppState>) -> AppResult<Json<Vec<User>>> {
    Ok(Json(users::list(&state.pool).await?))
}

#[derive(Deserialize)]
pub struct CreateBody {
    email: String,
}

pub async fn create(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    ApiJson(body): ApiJson<CreateBody>,
) -> AppResult<(StatusCode, Json<User>)> {
    let mut tx = state.pool.begin().await?;
    let user = users::create(&mut tx, &body.email).await?;
    audit::record(
        &mut tx,
        me.id,
        "user",
        user.id,
        "create",
        None,
        Some(audit::snapshot(&user)?),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn delete(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    let user = users::delete(&mut tx, id, me.id).await?;
    audit::record(
        &mut tx,
        me.id,
        "user",
        id,
        "delete",
        Some(audit::snapshot(&user)?),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
