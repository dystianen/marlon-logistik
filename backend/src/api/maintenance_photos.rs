use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};

use super::extract::CurrentUser;
use crate::domain::access::{check_edit, Table};
use crate::{
    domain::{
        audit::{record, snapshot},
        maintenance_photos::{self, MaintenancePhoto},
        photos::remove_files,
    },
    error::{AppError, AppResult},
    state::AppState,
};

pub async fn upload(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(maintenance_id): Path<i64>,
    headers: HeaderMap,
    body: Bytes,
) -> AppResult<(StatusCode, Json<MaintenancePhoto>)> {
    let ct = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let mut tx = state.pool.begin().await?;
    let p = maintenance_photos::save(
        &mut tx,
        state.storage.as_ref(),
        me.id,
        maintenance_id,
        ct,
        &body,
    )
    .await?;
    record(
        &mut tx,
        me.id,
        "maintenance_photo",
        p.id,
        "create",
        None,
        Some(snapshot(&p)?),
    )
    .await?;
    if let Err(e) = tx.commit().await {
        remove_files(state.storage.as_ref(), std::slice::from_ref(&p.file_name)).await;
        return Err(e.into());
    }
    Ok((StatusCode::CREATED, Json(p)))
}

pub async fn get(
    _: CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<Response> {
    let mut conn = state.pool.acquire().await?;
    let p = maintenance_photos::get(&mut conn, id).await?;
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

pub async fn delete(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::MaintenancePhotos, id).await?;
    let p = maintenance_photos::delete(&mut tx, id).await?;
    record(
        &mut tx,
        me.id,
        "maintenance_photo",
        id,
        "delete",
        Some(snapshot(&p)?),
        None,
    )
    .await?;
    tx.commit().await?;
    remove_files(state.storage.as_ref(), std::slice::from_ref(&p.file_name)).await;
    Ok(StatusCode::NO_CONTENT)
}
