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
        deposits::{self, Deposit, DepositInput, DepositSummary},
        payments::Payment,
    },
    error::AppResult,
    state::AppState,
};

/// Audits the order payments a deposit paid for.
pub(crate) async fn record_auto_payments(
    conn: &mut sqlx::PgConnection,
    user: i64,
    made: &[Payment],
) -> AppResult<()> {
    for p in made {
        record(
            conn,
            user,
            "payment",
            p.id,
            "create",
            None,
            Some(snapshot(p)?),
        )
        .await?;
    }
    Ok(())
}

pub async fn list(
    _: CurrentUser,
    State(state): State<AppState>,
    Path(customer_id): Path<i64>,
) -> AppResult<Json<DepositSummary>> {
    let mut conn = state.pool.acquire().await?;
    Ok(Json(deposits::summary(&mut conn, customer_id).await?))
}

pub async fn create(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(customer_id): Path<i64>,
    ApiJson(input): ApiJson<DepositInput>,
) -> AppResult<(StatusCode, Json<Deposit>)> {
    let mut tx = state.pool.begin().await?;
    deposits::lock_customer(&mut tx, customer_id).await?;
    let d = deposits::create(&mut tx, me.id, customer_id, input).await?;
    record(
        &mut tx,
        me.id,
        "deposit",
        d.id,
        "create",
        None,
        Some(snapshot(&d)?),
    )
    .await?;
    let made = deposits::apply_to_receivables(&mut tx, me.id, customer_id, d.date).await?;
    record_auto_payments(&mut tx, me.id, &made).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(d)))
}

pub async fn update(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(input): ApiJson<DepositInput>,
) -> AppResult<Json<Deposit>> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::CustomerDeposits, id).await?;
    let customer_id = deposits::get(&mut tx, id).await?.customer_id;
    deposits::lock_customer(&mut tx, customer_id).await?;
    let before = deposits::get(&mut tx, id).await?;
    let d = deposits::update(&mut tx, me.id, &before, input).await?;
    record(
        &mut tx,
        me.id,
        "deposit",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&d)?),
    )
    .await?;
    let made = deposits::apply_to_receivables(&mut tx, me.id, customer_id, d.date).await?;
    record_auto_payments(&mut tx, me.id, &made).await?;
    tx.commit().await?;
    Ok(Json(d))
}

pub async fn delete(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::CustomerDeposits, id).await?;
    let customer_id = deposits::get(&mut tx, id).await?.customer_id;
    deposits::lock_customer(&mut tx, customer_id).await?;
    let before = deposits::get(&mut tx, id).await?;
    deposits::delete(&mut tx, &before).await?;
    record(
        &mut tx,
        me.id,
        "deposit",
        id,
        "delete",
        Some(snapshot(&before)?),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
