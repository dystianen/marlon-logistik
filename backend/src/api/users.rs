use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::Deserialize;

use super::extract::{cookie_value, ApiJson, CurrentUser, SESSION_COOKIE};
use crate::{
    domain::{access::require_admin, audit, sessions, users, users::User},
    error::AppResult,
    password,
    state::AppState,
};

pub async fn list(_: CurrentUser, State(state): State<AppState>) -> AppResult<Json<Vec<User>>> {
    Ok(Json(users::list(&state.pool).await?))
}

#[derive(Deserialize)]
pub struct CreateBody {
    email: String,
    #[serde(default)]
    name: Option<String>,
    password: String,
    /// `admin` or `staf`; new users are staf unless stated.
    #[serde(default = "default_role")]
    role: String,
}

fn default_role() -> String {
    "staf".to_string()
}

pub async fn create(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    ApiJson(body): ApiJson<CreateBody>,
) -> AppResult<(StatusCode, Json<User>)> {
    require_admin(&me)?;
    password::validate(&body.password)?;
    let hash = password::hash(&body.password).await?;
    let mut tx = state.pool.begin().await?;
    let user = users::create(
        &mut tx,
        &body.email,
        body.name.as_deref(),
        &body.role,
        &hash,
    )
    .await?;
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
    require_admin(&me)?;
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

#[derive(Deserialize)]
pub struct PasswordBody {
    password: String,
}

/// Sets a new password: an admin for anyone, a staf user only for themselves.
/// The user is signed out everywhere else; the caller keeps their own session.
pub async fn set_password(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    ApiJson(body): ApiJson<PasswordBody>,
) -> AppResult<StatusCode> {
    if id != me.id {
        require_admin(&me)?;
    }
    password::validate(&body.password)?;
    let hash = password::hash(&body.password).await?;
    let mut tx = state.pool.begin().await?;
    let user = users::set_password_hash(&mut tx, id, &hash).await?;
    let keep = cookie_value(&headers, SESSION_COOKIE);
    sessions::delete_for_user(&mut tx, id, keep.as_deref()).await?;
    // The hash itself never goes into the audit log.
    let snap = audit::snapshot(&user)?;
    let mut after = snap.clone();
    after["passwordChanged"] = serde_json::Value::Bool(true);
    audit::record(
        &mut tx,
        me.id,
        "user",
        id,
        "update",
        Some(snap),
        Some(after),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct RoleBody {
    role: String,
}

/// Admin only; nobody changes their own role.
pub async fn set_role(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(body): ApiJson<RoleBody>,
) -> AppResult<Json<User>> {
    require_admin(&me)?;
    let mut tx = state.pool.begin().await?;
    let before = users::get_in(&mut tx, id).await?;
    let user = users::set_role(&mut tx, id, &body.role, me.id).await?;
    audit::record(
        &mut tx,
        me.id,
        "user",
        id,
        "update",
        Some(audit::snapshot(&before)?),
        Some(audit::snapshot(&user)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(user))
}
