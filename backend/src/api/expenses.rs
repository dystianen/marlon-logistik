use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use super::extract::{ApiJson, ApiQuery, CurrentUser};
use crate::domain::access::{check_edit, require_admin, Table};
use crate::{
    domain::{
        audit::{record, snapshot},
        expenses::{
            self, Category, CategoryInput, Expense, ExpenseFilter, ExpenseInput, ExpenseList,
        },
    },
    error::AppResult,
    state::AppState,
};

pub async fn categories(
    _: CurrentUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<Category>>> {
    Ok(Json(expenses::categories(&state.pool).await?))
}

pub async fn create_category(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    ApiJson(input): ApiJson<CategoryInput>,
) -> AppResult<(StatusCode, Json<Category>)> {
    let mut tx = state.pool.begin().await?;
    let c = expenses::create_category(&mut tx, input).await?;
    record(
        &mut tx,
        me.id,
        "expense_category",
        c.id,
        "create",
        None,
        Some(snapshot(&c)?),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(c)))
}

pub async fn rename_category(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(input): ApiJson<CategoryInput>,
) -> AppResult<Json<Category>> {
    require_admin(&me)?;
    let mut tx = state.pool.begin().await?;
    let before = expenses::get_category(&mut tx, id).await?;
    let c = expenses::rename_category(&mut tx, id, input).await?;
    record(
        &mut tx,
        me.id,
        "expense_category",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&c)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(c))
}

pub async fn delete_category(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    require_admin(&me)?;
    let mut tx = state.pool.begin().await?;
    let c = expenses::delete_category(&mut tx, id).await?;
    record(
        &mut tx,
        me.id,
        "expense_category",
        id,
        "delete",
        Some(snapshot(&c)?),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(f): ApiQuery<ExpenseFilter>,
) -> AppResult<Json<ExpenseList>> {
    Ok(Json(expenses::list(&state.pool, &f).await?))
}

pub async fn create(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    ApiJson(input): ApiJson<ExpenseInput>,
) -> AppResult<(StatusCode, Json<Expense>)> {
    let mut tx = state.pool.begin().await?;
    let e = expenses::create(&mut tx, me.id, input).await?;
    record(
        &mut tx,
        me.id,
        "expense",
        e.id,
        "create",
        None,
        Some(snapshot(&e)?),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(e)))
}

pub async fn update(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(input): ApiJson<ExpenseInput>,
) -> AppResult<Json<Expense>> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Expenses, id).await?;
    let before = expenses::get(&mut tx, id).await?;
    let e = expenses::update(&mut tx, me.id, id, input).await?;
    record(
        &mut tx,
        me.id,
        "expense",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&e)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(e))
}

pub async fn delete(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Expenses, id).await?;
    let e = expenses::delete(&mut tx, id).await?;
    record(
        &mut tx,
        me.id,
        "expense",
        id,
        "delete",
        Some(snapshot(&e)?),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
