use chrono::Datelike;
use serde::Serialize;

use crate::{
    domain::{
        orders::{self, OrderView},
        payments,
        reports::{self, Period},
        taxes::{self, DueTax},
    },
    error::AppResult,
    state::AppState,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub month_profit: i64,
    pub month_revenue: i64,
    pub orders_on_road: i64,
    pub receivables_total: i64,
    pub receivables_count: i64,
    pub taxes_due: Vec<DueTax>,
    pub recent_orders: Vec<OrderView>,
}

pub async fn build(state: &AppState) -> AppResult<Dashboard> {
    let pool = &state.pool;
    let today = state.today();
    let first = today.with_day(1).unwrap_or(today);
    let period = Period::parse(
        &reports::PeriodQuery {
            month: Some(first.format("%Y-%m").to_string()),
            ..Default::default()
        },
        today,
    )?;
    let pl = reports::profit_loss(pool, &period).await?;
    let on_road: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM delivery_orders o WHERE o.status = 'berangkat' \
         AND NOT EXISTS (SELECT 1 FROM receipts r WHERE r.do_id = o.id)",
    )
    .fetch_one(pool)
    .await?;
    let rec = payments::receivables(pool, today).await?;
    let recent_ids: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM delivery_orders ORDER BY created_at DESC, id DESC LIMIT 5",
    )
    .fetch_all(pool)
    .await?;
    let mut conn = pool.acquire().await?;
    let mut recent_orders = Vec::with_capacity(recent_ids.len());
    for id in recent_ids {
        recent_orders.push(orders::get(&mut conn, id).await?);
    }
    Ok(Dashboard {
        month_profit: pl.net_profit,
        month_revenue: pl.revenue,
        orders_on_road: on_road,
        receivables_total: rec.total,
        receivables_count: rec.customers.iter().map(|c| c.orders.len() as i64).sum(),
        taxes_due: taxes::due(pool, today, Some(5)).await?,
        recent_orders,
    })
}
