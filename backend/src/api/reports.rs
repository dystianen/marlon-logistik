use axum::{extract::State, Json};

use super::extract::{ApiQuery, CurrentUser};
use crate::{
    domain::{
        orders::OrderView,
        payments::{self, Receivables},
        reports::{self, Period, PeriodQuery, ProfitLoss, Spending, VehicleRow},
    },
    error::AppResult,
    state::AppState,
};

pub async fn profit_loss(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(q): ApiQuery<PeriodQuery>,
) -> AppResult<Json<ProfitLoss>> {
    let p = Period::parse(&q, state.today())?;
    Ok(Json(reports::profit_loss(&state.pool, &p).await?))
}

pub async fn vehicles(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(q): ApiQuery<PeriodQuery>,
) -> AppResult<Json<Vec<VehicleRow>>> {
    let p = Period::parse(&q, state.today())?;
    Ok(Json(reports::per_vehicle(&state.pool, &p).await?))
}

pub async fn orders(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(q): ApiQuery<PeriodQuery>,
) -> AppResult<Json<Vec<OrderView>>> {
    let p = Period::parse(&q, state.today())?;
    Ok(Json(reports::orders(&state.pool, &p).await?))
}

pub async fn receivables(
    _: CurrentUser,
    State(state): State<AppState>,
) -> AppResult<Json<Receivables>> {
    Ok(Json(
        payments::receivables(&state.pool, state.today()).await?,
    ))
}

pub async fn spending(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(q): ApiQuery<PeriodQuery>,
) -> AppResult<Json<Spending>> {
    let p = Period::parse(&q, state.today())?;
    Ok(Json(reports::spending(&state.pool, &p).await?))
}
