use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};

use super::extract::{ApiJson, CurrentUser};
use crate::domain::access::{check_edit, check_receipt_edit, Table};
use crate::{
    domain::{
        audit::{record, snapshot},
        deposits, notify_text, orders,
        photos::{self, Photo},
        receipts::{self, ReceiptInput, ReceiptView},
    },
    error::{AppError, AppResult},
    state::AppState,
};

pub async fn get(
    _: CurrentUser,
    State(state): State<AppState>,
    Path(do_id): Path<i64>,
) -> AppResult<Json<ReceiptView>> {
    let mut conn = state.pool.acquire().await?;
    Ok(Json(
        receipts::find(&mut conn, do_id)
            .await?
            .ok_or(AppError::NotFound)?,
    ))
}

pub async fn put(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(do_id): Path<i64>,
    ApiJson(input): ApiJson<ReceiptInput>,
) -> AppResult<Json<ReceiptView>> {
    let mut tx = state.pool.begin().await?;
    check_receipt_edit(&mut tx, &me, do_id).await?;
    let customer_id = orders::get(&mut tx, do_id).await?.customer.id;
    // Customer before order, the same lock order as adding a deposit.
    deposits::lock_customer(&mut tx, customer_id).await?;
    let before = receipts::find(&mut tx, do_id).await?;
    let r = receipts::put(&mut tx, me.id, do_id, input).await?;
    let action = if before.is_some() { "update" } else { "create" };
    let is_new = before.is_none();
    let before = before.map(|b| snapshot(&b)).transpose()?;
    record(
        &mut tx,
        me.id,
        "receipt",
        r.id,
        action,
        before,
        Some(snapshot(&r)?),
    )
    .await?;
    // Received: pay what is owed from the customer's deposit.
    let made = deposits::apply_to_order(&mut tx, me.id, do_id, r.date).await?;
    super::deposits::record_auto_payments(&mut tx, me.id, made.as_slice()).await?;
    let order = orders::get(&mut tx, do_id).await?;
    let mut notes = vec![];
    if is_new {
        let n = notify_text::receipt_created(&me, &order, &r.receiver_name);
        notes.extend(super::notify_others(&mut tx, &me, n).await?);
    }
    let short = r.items.iter().filter(|i| i.shortage != "0.00").count();
    if short > 0 {
        let n = notify_text::shortage(&order, r.id, short);
        notes.extend(super::notify_others(&mut tx, &me, n).await?);
    }
    tx.commit().await?;
    super::after_commit(&state, notes);
    Ok(Json(r))
}

pub async fn delete(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(do_id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_receipt_edit(&mut tx, &me, do_id).await?;
    let (r, files) = receipts::delete(&mut tx, do_id).await?;
    record(
        &mut tx,
        me.id,
        "receipt",
        r.id,
        "delete",
        Some(snapshot(&r)?),
        None,
    )
    .await?;
    tx.commit().await?;
    photos::remove_files(state.storage.as_ref(), &files).await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn upload_photo(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(do_id): Path<i64>,
    headers: HeaderMap,
    body: Bytes,
) -> AppResult<(StatusCode, Json<Photo>)> {
    let ct = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let mut tx = state.pool.begin().await?;
    let p = photos::save(&mut tx, state.storage.as_ref(), me.id, do_id, ct, &body).await?;
    record(
        &mut tx,
        me.id,
        "receipt_photo",
        p.id,
        "create",
        None,
        Some(snapshot(&p)?),
    )
    .await?;
    if let Err(e) = tx.commit().await {
        photos::remove_files(state.storage.as_ref(), std::slice::from_ref(&p.file_name)).await;
        return Err(e.into());
    }
    Ok((StatusCode::CREATED, Json(p)))
}

pub async fn get_photo(
    _: CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<Response> {
    let mut conn = state.pool.acquire().await?;
    let p = photos::get(&mut conn, id).await?;
    let bytes = state
        .storage
        .get(&p.file_name)
        .await
        .map_err(AppError::Internal)?
        .ok_or(AppError::NotFound)?;
    Ok((
        [
            (header::CONTENT_TYPE, p.content_type),
            (header::CACHE_CONTROL, "private, max-age=86400".to_string()),
        ],
        bytes,
    )
        .into_response())
}

pub async fn delete_photo(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::ReceiptPhotos, id).await?;
    let p = photos::delete(&mut tx, id).await?;
    record(
        &mut tx,
        me.id,
        "receipt_photo",
        id,
        "delete",
        Some(snapshot(&p)?),
        None,
    )
    .await?;
    tx.commit().await?;
    photos::remove_files(state.storage.as_ref(), std::slice::from_ref(&p.file_name)).await;
    Ok(StatusCode::NO_CONTENT)
}
