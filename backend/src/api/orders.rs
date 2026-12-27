use crate::domain::access::{check_edit, Table};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use sqlx::PgConnection;

use super::extract::{ApiJson, ApiQuery, CurrentUser};
use crate::{
    domain::{
        audit::{record, snapshot},
        notify_text,
        orders::{self, Created, OrderFilter, OrderInput, OrderView},
        photos,
    },
    error::AppResult,
    state::AppState,
};

/// Audits a customer created on the fly from an order form.
async fn audit_new_customer(
    conn: &mut PgConnection,
    user: i64,
    created: &Created,
) -> AppResult<()> {
    if let Some(c) = &created.new_customer {
        record(
            conn,
            user,
            "customer",
            c.id,
            "create",
            None,
            Some(snapshot(c)?),
        )
        .await?;
    }
    Ok(())
}

pub async fn list(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(f): ApiQuery<OrderFilter>,
) -> AppResult<Json<Vec<OrderView>>> {
    let mut conn = state.pool.acquire().await?;
    Ok(Json(orders::list(&mut conn, &f).await?))
}

pub async fn page(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(f): ApiQuery<OrderFilter>,
) -> AppResult<Json<orders::OrderPage>> {
    let cursor = f.cursor.as_deref().map(orders::parse_cursor).transpose()?;
    let mut conn = state.pool.acquire().await?;
    Ok(Json(
        orders::page(&mut conn, &f, f.limit.unwrap_or(30), cursor).await?,
    ))
}

pub async fn get(
    _: CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<Json<OrderView>> {
    let mut conn = state.pool.acquire().await?;
    Ok(Json(orders::get(&mut conn, id).await?))
}

pub async fn create(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    ApiJson(input): ApiJson<OrderInput>,
) -> AppResult<(StatusCode, Json<OrderView>)> {
    let mut tx = state.pool.begin().await?;
    let created = orders::create(&mut tx, me.id, input).await?;
    audit_new_customer(&mut tx, me.id, &created).await?;
    let o = created.order;
    record(
        &mut tx,
        me.id,
        "order",
        o.id,
        "create",
        None,
        Some(snapshot(&o)?),
    )
    .await?;
    let notes = super::notify_others(&mut tx, &me, notify_text::order_created(&me, &o)).await?;
    tx.commit().await?;
    super::after_commit(&state, notes);
    Ok((StatusCode::CREATED, Json(o)))
}

pub async fn update(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(input): ApiJson<OrderInput>,
) -> AppResult<Json<OrderView>> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Orders, id).await?;
    orders::lock_stored_status(&mut tx, id).await?;
    let before = orders::get(&mut tx, id).await?;
    let created = orders::update(&mut tx, me.id, id, input).await?;
    audit_new_customer(&mut tx, me.id, &created).await?;
    let o = created.order;
    record(
        &mut tx,
        me.id,
        "order",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&o)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(o))
}

pub async fn depart(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<Json<OrderView>> {
    let mut tx = state.pool.begin().await?;
    let before = orders::get(&mut tx, id).await?;
    let o = orders::depart(&mut tx, me.id, id).await?;
    record(
        &mut tx,
        me.id,
        "order",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&o)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(o))
}

#[derive(Deserialize)]
pub struct CancelBody {
    #[serde(default)]
    reason: String,
}

pub async fn cancel(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(body): ApiJson<CancelBody>,
) -> AppResult<Json<OrderView>> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Orders, id).await?;
    let before = orders::get(&mut tx, id).await?;
    let o = orders::cancel(&mut tx, me.id, id, &body.reason).await?;
    record(
        &mut tx,
        me.id,
        "order",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&o)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(o))
}

pub async fn delete(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Orders, id).await?;
    let files = photos::files_for_order(&mut tx, id).await?;
    let o = orders::delete(&mut tx, id).await?;
    record(
        &mut tx,
        me.id,
        "order",
        id,
        "delete",
        Some(snapshot(&o)?),
        None,
    )
    .await?;
    tx.commit().await?;
    photos::remove_files(state.storage.as_ref(), &files).await;
    Ok(StatusCode::NO_CONTENT)
}
