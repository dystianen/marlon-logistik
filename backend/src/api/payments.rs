use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use super::extract::{ApiJson, CurrentUser};
use crate::domain::access::{check_edit, Table};
use crate::{
    domain::{
        audit::{record, snapshot},
        notify_text, orders,
        payments::{self, Payment, PaymentInput, Receivables},
    },
    error::AppResult,
    state::AppState,
};

pub async fn list(
    _: CurrentUser,
    State(state): State<AppState>,
    Path(do_id): Path<i64>,
) -> AppResult<Json<Vec<Payment>>> {
    let mut conn = state.pool.acquire().await?;
    orders::get(&mut conn, do_id).await?;
    Ok(Json(payments::for_order(&mut conn, do_id).await?))
}

pub async fn create(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(do_id): Path<i64>,
    ApiJson(input): ApiJson<PaymentInput>,
) -> AppResult<(StatusCode, Json<Payment>)> {
    let mut tx = state.pool.begin().await?;
    let order = orders::get(&mut tx, do_id).await?;
    let p = payments::create(&mut tx, me.id, do_id, input).await?;
    record(
        &mut tx,
        me.id,
        "payment",
        p.id,
        "create",
        None,
        Some(snapshot(&p)?),
    )
    .await?;
    let n = notify_text::payment_created(&me, &order, p.amount);
    let notes = super::notify_others(&mut tx, &me, n).await?;
    tx.commit().await?;
    super::after_commit(&state, notes);
    Ok((StatusCode::CREATED, Json(p)))
}

pub async fn update(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(input): ApiJson<PaymentInput>,
) -> AppResult<Json<Payment>> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Payments, id).await?;
    let before = payments::get(&mut tx, id).await?;
    let p = payments::update(&mut tx, me.id, id, input).await?;
    record(
        &mut tx,
        me.id,
        "payment",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&p)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(p))
}

pub async fn delete(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Payments, id).await?;
    let p = payments::delete(&mut tx, id).await?;
    record(
        &mut tx,
        me.id,
        "payment",
        id,
        "delete",
        Some(snapshot(&p)?),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn receivables(
    _: CurrentUser,
    State(state): State<AppState>,
) -> AppResult<Json<Receivables>> {
    Ok(Json(
        payments::receivables(&state.pool, state.today()).await?,
    ))
}
