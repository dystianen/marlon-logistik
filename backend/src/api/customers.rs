use crate::domain::access::{check_edit, Table};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use super::extract::{ApiJson, ApiQuery, CurrentUser};
use crate::{
    domain::{
        audit::{record, snapshot},
        customers::{self, Customer, CustomerInput},
    },
    error::AppResult,
    state::AppState,
};

#[derive(Deserialize)]
pub struct ListQuery {
    q: Option<String>,
}

pub async fn list(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(q): ApiQuery<ListQuery>,
) -> AppResult<Json<Vec<Customer>>> {
    Ok(Json(customers::list(&state.pool, q.q.as_deref()).await?))
}

pub async fn create(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    ApiJson(input): ApiJson<CustomerInput>,
) -> AppResult<(StatusCode, Json<Customer>)> {
    let mut tx = state.pool.begin().await?;
    let c = customers::create(&mut tx, me.id, input).await?;
    record(
        &mut tx,
        me.id,
        "customer",
        c.id,
        "create",
        None,
        Some(snapshot(&c)?),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(c)))
}

pub async fn update(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(input): ApiJson<CustomerInput>,
) -> AppResult<Json<Customer>> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Customers, id).await?;
    let before = customers::get(&mut tx, id).await?;
    let c = customers::update(&mut tx, me.id, id, input).await?;
    record(
        &mut tx,
        me.id,
        "customer",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&c)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(c))
}

pub async fn delete(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Customers, id).await?;
    let c = customers::delete(&mut tx, id).await?;
    record(
        &mut tx,
        me.id,
        "customer",
        id,
        "delete",
        Some(snapshot(&c)?),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
