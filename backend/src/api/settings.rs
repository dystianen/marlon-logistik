use axum::{extract::State, Json};

use super::extract::{ApiJson, ApiQuery, CurrentUser};
use crate::domain::access::require_admin;
use crate::{
    domain::{
        audit::{self, record, snapshot, AuditEntry, AuditFilter},
        dashboard::{self, Dashboard, MonthCosts},
        settings::{self, BusinessSettings},
    },
    error::AppResult,
    state::AppState,
};

pub async fn get(
    _: CurrentUser,
    State(state): State<AppState>,
) -> AppResult<Json<BusinessSettings>> {
    Ok(Json(settings::get(&state.pool).await?))
}

pub async fn put(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    ApiJson(input): ApiJson<BusinessSettings>,
) -> AppResult<Json<BusinessSettings>> {
    require_admin(&me)?;
    let mut tx = state.pool.begin().await?;
    let before = settings::get_conn(&mut tx).await?;
    let s = settings::update(&mut tx, input).await?;
    record(
        &mut tx,
        me.id,
        "settings",
        1,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&s)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(s))
}

pub async fn audit_list(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(f): ApiQuery<AuditFilter>,
) -> AppResult<Json<Vec<AuditEntry>>> {
    Ok(Json(audit::list(&state.pool, &f).await?))
}

pub async fn dashboard(
    _: CurrentUser,
    State(state): State<AppState>,
) -> AppResult<Json<Dashboard>> {
    Ok(Json(dashboard::build(&state).await?))
}

#[derive(serde::Deserialize)]
pub struct CostsQuery {
    category: Option<String>,
}

/// This month's cost breakdown for the dashboard, for all vehicles or one category.
pub async fn dashboard_costs(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(q): ApiQuery<CostsQuery>,
) -> AppResult<Json<MonthCosts>> {
    Ok(Json(
        dashboard::month_costs(&state, q.category.as_deref()).await?,
    ))
}
