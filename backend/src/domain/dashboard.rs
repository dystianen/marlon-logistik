use chrono::Datelike;
use serde::Serialize;

use crate::{
    domain::{
        orders::{self, OrderView},
        payments,
        reports::{self, Period},
        taxes::{self, DueTax},
        vehicles,
    },
    error::{validation, AppResult},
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
    pub prev_month_profit: i64,
    /// Last 6 months, oldest first, ending with the current month.
    pub trend: Vec<TrendPoint>,
    pub cost_breakdown: CostBreakdown,
    /// Profit per truck this month, best first (the app shows the top 5 per category).
    pub vehicle_profit: Vec<VehicleProfit>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrendPoint {
    pub month: String,
    pub revenue: i64,
    pub net_profit: i64,
}

#[derive(Debug, Serialize)]
pub struct CostBreakdown {
    pub departure: i64,
    /// Loading + unloading fees.
    pub handling: i64,
    pub maintenance: i64,
    pub taxes: i64,
    pub expenses: i64,
    /// Uang jalan of operational vehicles.
    pub trips: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleProfit {
    pub vehicle_id: i64,
    pub plate: String,
    /// `lintas` or `operasional`.
    pub category: String,
    pub profit: i64,
}

impl From<&reports::ProfitLoss> for CostBreakdown {
    fn from(pl: &reports::ProfitLoss) -> Self {
        CostBreakdown {
            departure: pl.do_costs.departure,
            handling: pl.do_costs.loading + pl.do_costs.unloading,
            maintenance: pl.maintenance,
            taxes: pl.taxes,
            expenses: pl.expenses,
            trips: pl.trips,
        }
    }
}

/// This month's costs, revenue and profit, optionally for one vehicle category.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthCosts {
    pub category: Option<String>,
    pub revenue: i64,
    pub profit: i64,
    pub cost_breakdown: CostBreakdown,
}

pub async fn month_costs(state: &AppState, category: Option<&str>) -> AppResult<MonthCosts> {
    let category = match category.map(str::trim).filter(|c| !c.is_empty()) {
        None => None,
        Some(c) if vehicles::CATEGORIES.contains(&c) => Some(c),
        Some(_) => return Err(validation("Tipe armada tidak valid")),
    };
    let today = state.today();
    let first = today.with_day(1).unwrap_or(today);
    let pl = reports::profit_loss_for(&state.pool, &reports::month_of(first), category).await?;
    Ok(MonthCosts {
        category: category.map(str::to_string),
        revenue: pl.revenue,
        profit: pl.net_profit,
        cost_breakdown: CostBreakdown::from(&pl),
    })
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
    let mut trend = Vec::with_capacity(6);
    for back in (0..6).rev() {
        let first_m = first
            .checked_sub_months(chrono::Months::new(back))
            .unwrap_or(first);
        let p = reports::profit_loss(pool, &reports::month_of(first_m)).await?;
        trend.push(TrendPoint {
            month: first_m.format("%Y-%m").to_string(),
            revenue: p.revenue,
            net_profit: p.net_profit,
        });
    }
    let prev_month_profit = trend.get(4).map(|t| t.net_profit).unwrap_or(0);
    let mut vehicle_profit: Vec<VehicleProfit> = reports::per_vehicle(pool, &period)
        .await?
        .into_iter()
        .map(|r| VehicleProfit {
            vehicle_id: r.vehicle_id,
            plate: r.plate,
            category: r.category,
            profit: r.profit,
        })
        .collect();
    vehicle_profit.sort_by_key(|v| std::cmp::Reverse(v.profit));
    let cost_breakdown = CostBreakdown::from(&pl);
    Ok(Dashboard {
        prev_month_profit,
        trend,
        cost_breakdown,
        vehicle_profit,
        month_profit: pl.net_profit,
        month_revenue: pl.revenue,
        orders_on_road: on_road,
        receivables_total: rec.total,
        receivables_count: rec.customers.iter().map(|c| c.orders.len() as i64).sum(),
        taxes_due: taxes::due(pool, today, Some(5)).await?,
        recent_orders,
    })
}
