use chrono::{Datelike, Months, NaiveDate};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::{
    domain::orders::{self, OrderFilter, OrderView},
    error::{validation, AppResult},
};

/// An inclusive date range.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Period {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Debug, Default, Deserialize)]
pub struct PeriodQuery {
    pub month: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

fn month_period(first: NaiveDate) -> Period {
    let next = first.checked_add_months(Months::new(1)).unwrap_or(first);
    Period {
        from: first,
        to: next.pred_opt().unwrap_or(first),
    }
}

impl Period {
    /// `?month=YYYY-MM`, or `?from=&to=`, or the month containing `today`.
    pub fn parse(q: &PeriodQuery, today: NaiveDate) -> AppResult<Period> {
        let bad_date = || validation("Tanggal periode tidak valid");
        let period = if let Some(m) = q.month.as_deref().filter(|m| !m.is_empty()) {
            let first = NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d")
                .map_err(|_| validation("Bulan tidak valid (format YYYY-MM)"))?;
            month_period(first)
        } else {
            match (q.from.as_deref(), q.to.as_deref()) {
                (None, None) => month_period(today.with_day(1).unwrap_or(today)),
                (Some(f), Some(t)) => Period {
                    from: f.parse().map_err(|_| bad_date())?,
                    to: t.parse().map_err(|_| bad_date())?,
                },
                _ => return Err(validation("Isi tanggal awal dan tanggal akhir")),
            }
        };
        if period.from > period.to {
            return Err(validation("Tanggal awal harus sebelum tanggal akhir"));
        }
        if (period.to - period.from).num_days() >= 366 {
            return Err(validation("Periode maksimal 1 tahun"));
        }
        Ok(period)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DoCosts {
    pub departure: i64,
    pub loading: i64,
    pub unloading: i64,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfitLoss {
    pub period: Period,
    pub revenue: i64,
    pub do_costs: DoCosts,
    pub gross_profit: i64,
    pub maintenance: i64,
    pub taxes: i64,
    pub expenses: i64,
    /// Uang jalan of operational vehicles.
    pub trips: i64,
    pub net_profit: i64,
    pub order_count: i64,
    pub provisional_count: i64,
}

pub async fn profit_loss(pool: &PgPool, p: &Period) -> AppResult<ProfitLoss> {
    profit_loss_for(pool, p, None).await
}

/// [`profit_loss`] limited to vehicles of `category` (`lintas` / `operasional`). With a
/// category, only costs tied to a vehicle of that category count: expenses without a vehicle
/// (salaries, rent) are left out.
pub async fn profit_loss_for(
    pool: &PgPool,
    p: &Period,
    category: Option<&str>,
) -> AppResult<ProfitLoss> {
    let (revenue, departure, loading, unloading, order_count, provisional_count): (
        i64,
        i64,
        i64,
        i64,
        i64,
        i64,
    ) = sqlx::query_as(
        "SELECT \
               COALESCE(SUM(o.price) FILTER (WHERE o.status <> 'batal'), 0)::bigint, \
               COALESCE(SUM(o.departure_cost), 0)::bigint, \
               COALESCE(SUM(o.loading_fee), 0)::bigint, \
               COALESCE(SUM(r.unloading_fee) FILTER (WHERE o.status <> 'batal'), 0)::bigint, \
               COUNT(*) FILTER (WHERE o.status <> 'batal'), \
               COUNT(*) FILTER (WHERE o.status <> 'batal' AND r.id IS NULL) \
             FROM delivery_orders o LEFT JOIN receipts r ON r.do_id = o.id \
             JOIN vehicles v ON v.id = o.vehicle_id \
             WHERE o.date BETWEEN $1 AND $2 AND ($3::text IS NULL OR v.category = $3)",
    )
    .bind(p.from)
    .bind(p.to)
    .bind(category)
    .fetch_one(pool)
    .await?;
    let (maintenance, taxes, expenses, trips): (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT \
           (SELECT COALESCE(SUM(x.cost), 0) FROM maintenances x JOIN vehicles v ON v.id = x.vehicle_id \
             WHERE x.date BETWEEN $1 AND $2 AND ($3::text IS NULL OR v.category = $3))::bigint, \
           (SELECT COALESCE(SUM(x.cost), 0) FROM vehicle_taxes x JOIN vehicles v ON v.id = x.vehicle_id \
             WHERE x.paid_date BETWEEN $1 AND $2 AND ($3::text IS NULL OR v.category = $3))::bigint, \
           (SELECT COALESCE(SUM(x.amount), 0) FROM expenses x LEFT JOIN vehicles v ON v.id = x.vehicle_id \
             WHERE x.date BETWEEN $1 AND $2 AND ($3::text IS NULL OR v.category = $3))::bigint, \
           (SELECT COALESCE(SUM(x.amount), 0) FROM operational_trips x JOIN vehicles v ON v.id = x.vehicle_id \
             WHERE x.date BETWEEN $1 AND $2 AND ($3::text IS NULL OR v.category = $3))::bigint",
    )
    .bind(p.from)
    .bind(p.to)
    .bind(category)
    .fetch_one(pool)
    .await?;
    let total = departure + loading + unloading;
    let gross_profit = revenue - total;
    Ok(ProfitLoss {
        period: *p,
        revenue,
        do_costs: DoCosts {
            departure,
            loading,
            unloading,
            total,
        },
        gross_profit,
        maintenance,
        taxes,
        expenses,
        trips,
        net_profit: gross_profit - maintenance - taxes - expenses - trips,
        order_count,
        provisional_count,
    })
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct VehicleRow {
    pub vehicle_id: i64,
    pub plate: String,
    /// `lintas` or `operasional` (no DOs: only costs).
    pub category: String,
    pub order_count: i64,
    pub revenue: i64,
    pub do_costs: i64,
    pub maintenance: i64,
    pub taxes: i64,
    /// Expenses tied to the truck plus its uang jalan (operational vehicles).
    pub expenses: i64,
    pub profit: i64,
}

/// Per-truck figures with the same rules as [`profit_loss`]; only expenses tied to a truck count,
/// and uang jalan of operational vehicles is counted with them.
/// Trucks with no activity in the period are left out.
pub async fn per_vehicle(pool: &PgPool, p: &Period) -> AppResult<Vec<VehicleRow>> {
    Ok(sqlx::query_as(
        "WITH d AS ( \
           SELECT o.vehicle_id, \
             COUNT(*) FILTER (WHERE o.status <> 'batal') AS order_count, \
             COALESCE(SUM(o.price) FILTER (WHERE o.status <> 'batal'), 0) AS revenue, \
             COALESCE(SUM(o.departure_cost + o.loading_fee), 0) \
               + COALESCE(SUM(r.unloading_fee) FILTER (WHERE o.status <> 'batal'), 0) AS do_costs \
           FROM delivery_orders o LEFT JOIN receipts r ON r.do_id = o.id \
           WHERE o.date BETWEEN $1 AND $2 GROUP BY o.vehicle_id), \
         m AS (SELECT vehicle_id, SUM(cost) AS total FROM maintenances \
               WHERE date BETWEEN $1 AND $2 GROUP BY vehicle_id), \
         t AS (SELECT vehicle_id, SUM(cost) AS total FROM vehicle_taxes \
               WHERE paid_date BETWEEN $1 AND $2 GROUP BY vehicle_id), \
         e AS (SELECT vehicle_id, SUM(amount) AS total FROM ( \
                 SELECT vehicle_id, amount FROM expenses \
                   WHERE date BETWEEN $1 AND $2 AND vehicle_id IS NOT NULL \
                 UNION ALL SELECT vehicle_id, amount FROM operational_trips \
                   WHERE date BETWEEN $1 AND $2) x GROUP BY vehicle_id) \
         SELECT v.id AS vehicle_id, v.plate, v.category, \
           COALESCE(d.order_count, 0)::bigint AS order_count, \
           COALESCE(d.revenue, 0)::bigint AS revenue, \
           COALESCE(d.do_costs, 0)::bigint AS do_costs, \
           COALESCE(m.total, 0)::bigint AS maintenance, \
           COALESCE(t.total, 0)::bigint AS taxes, \
           COALESCE(e.total, 0)::bigint AS expenses, \
           (COALESCE(d.revenue, 0) - COALESCE(d.do_costs, 0) - COALESCE(m.total, 0) \
             - COALESCE(t.total, 0) - COALESCE(e.total, 0))::bigint AS profit \
         FROM vehicles v \
         LEFT JOIN d ON d.vehicle_id = v.id LEFT JOIN m ON m.vehicle_id = v.id \
         LEFT JOIN t ON t.vehicle_id = v.id LEFT JOIN e ON e.vehicle_id = v.id \
         WHERE d.vehicle_id IS NOT NULL OR m.vehicle_id IS NOT NULL \
           OR t.vehicle_id IS NOT NULL OR e.vehicle_id IS NOT NULL \
         ORDER BY v.plate",
    )
    .bind(p.from)
    .bind(p.to)
    .fetch_all(pool)
    .await?)
}

pub async fn orders(pool: &PgPool, p: &Period) -> AppResult<Vec<OrderView>> {
    let mut conn = pool.acquire().await?;
    let filter = OrderFilter {
        from: Some(p.from),
        to: Some(p.to),
        ..Default::default()
    };
    let mut list = orders::list(&mut conn, &filter).await?;
    list.reverse(); // oldest first reads better in a report
    Ok(list)
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceItem {
    pub date: NaiveDate,
    pub plate: String,
    pub description: String,
    pub workshop: Option<String>,
    pub cost: i64,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TaxItem {
    pub paid_date: NaiveDate,
    pub plate: String,
    pub kind: String,
    pub due_date: NaiveDate,
    pub cost: i64,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseItem {
    pub date: NaiveDate,
    #[serde(skip)]
    pub category: String,
    pub description: Option<String>,
    pub plate: Option<String>,
    pub amount: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Section<T> {
    pub total: i64,
    pub items: Vec<T>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CategoryGroup {
    pub name: String,
    pub total: i64,
    pub items: Vec<ExpenseItem>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseSection {
    pub total: i64,
    pub by_category: Vec<CategoryGroup>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Spending {
    pub maintenance: Section<MaintenanceItem>,
    pub taxes: Section<TaxItem>,
    pub expenses: ExpenseSection,
}

pub async fn spending(pool: &PgPool, p: &Period) -> AppResult<Spending> {
    let m: Vec<MaintenanceItem> = sqlx::query_as(
        "SELECT m.date, v.plate, m.description, m.workshop, m.cost FROM maintenances m \
         JOIN vehicles v ON v.id = m.vehicle_id WHERE m.date BETWEEN $1 AND $2 ORDER BY m.date, m.id",
    )
    .bind(p.from)
    .bind(p.to)
    .fetch_all(pool)
    .await?;
    let t: Vec<TaxItem> = sqlx::query_as(
        "SELECT t.paid_date, v.plate, t.kind, t.due_date, t.cost FROM vehicle_taxes t \
         JOIN vehicles v ON v.id = t.vehicle_id WHERE t.paid_date BETWEEN $1 AND $2 \
         ORDER BY t.paid_date, t.id",
    )
    .bind(p.from)
    .bind(p.to)
    .fetch_all(pool)
    .await?;
    let e: Vec<ExpenseItem> = sqlx::query_as(
        "SELECT e.date, c.name AS category, e.description, v.plate, e.amount FROM expenses e \
         JOIN expense_categories c ON c.id = e.category_id LEFT JOIN vehicles v ON v.id = e.vehicle_id \
         WHERE e.date BETWEEN $1 AND $2 ORDER BY c.id, e.date, e.id",
    )
    .bind(p.from)
    .bind(p.to)
    .fetch_all(pool)
    .await?;
    let trips: Vec<ExpenseItem> = sqlx::query_as(
        "SELECT t.date, 'Uang jalan operasional' AS category, \
           'Ke ' || t.destination || COALESCE(' · ' || t.notes, '') AS description, \
           v.plate, t.amount FROM operational_trips t JOIN vehicles v ON v.id = t.vehicle_id \
         WHERE t.date BETWEEN $1 AND $2 ORDER BY t.date, t.id",
    )
    .bind(p.from)
    .bind(p.to)
    .fetch_all(pool)
    .await?;
    let mut groups: Vec<CategoryGroup> = vec![];
    // Uang jalan comes last, as its own group in the expenses section.
    for item in e.into_iter().chain(trips) {
        match groups.last_mut() {
            Some(g) if g.name == item.category => {
                g.total += item.amount;
                g.items.push(item);
            }
            _ => groups.push(CategoryGroup {
                name: item.category.clone(),
                total: item.amount,
                items: vec![item],
            }),
        }
    }
    Ok(Spending {
        maintenance: Section {
            total: m.iter().map(|x| x.cost).sum(),
            items: m,
        },
        taxes: Section {
            total: t.iter().map(|x| x.cost).sum(),
            items: t,
        },
        expenses: ExpenseSection {
            total: groups.iter().map(|g| g.total).sum(),
            by_category: groups,
        },
    })
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthRow {
    /// `"2026-01"`, or `"total"` for the totals row.
    pub month: String,
    pub revenue: i64,
    pub do_costs: i64,
    pub maintenance: i64,
    pub taxes: i64,
    /// Monthly expenses plus uang jalan of operational vehicles.
    pub expenses: i64,
    pub net_profit: i64,
    pub order_count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Yearly {
    pub year: i32,
    pub months: Vec<MonthRow>,
    pub totals: MonthRow,
    pub per_vehicle: Vec<VehicleRow>,
}

/// The calendar month starting at `first`.
pub fn month_of(first: NaiveDate) -> Period {
    month_period(first)
}

/// Profit-loss for each month of `year` (same rules as [`profit_loss`]) and per truck for the year.
pub async fn yearly(pool: &PgPool, year: i32) -> AppResult<Yearly> {
    if !(2000..=2100).contains(&year) {
        return Err(validation("Tahun tidak valid"));
    }
    let mut months = Vec::with_capacity(12);
    let mut totals = MonthRow {
        month: "total".into(),
        revenue: 0,
        do_costs: 0,
        maintenance: 0,
        taxes: 0,
        expenses: 0,
        net_profit: 0,
        order_count: 0,
    };
    for m in 1..=12 {
        let first =
            NaiveDate::from_ymd_opt(year, m, 1).ok_or_else(|| validation("Tahun tidak valid"))?;
        let pl = profit_loss(pool, &month_period(first)).await?;
        let row = MonthRow {
            month: first.format("%Y-%m").to_string(),
            revenue: pl.revenue,
            do_costs: pl.do_costs.total,
            maintenance: pl.maintenance,
            taxes: pl.taxes,
            expenses: pl.expenses + pl.trips,
            net_profit: pl.net_profit,
            order_count: pl.order_count,
        };
        totals.revenue += row.revenue;
        totals.do_costs += row.do_costs;
        totals.maintenance += row.maintenance;
        totals.taxes += row.taxes;
        totals.expenses += row.expenses;
        totals.net_profit += row.net_profit;
        totals.order_count += row.order_count;
        months.push(row);
    }
    let whole = Period {
        from: NaiveDate::from_ymd_opt(year, 1, 1).ok_or_else(|| validation("Tahun tidak valid"))?,
        to: NaiveDate::from_ymd_opt(year, 12, 31).ok_or_else(|| validation("Tahun tidak valid"))?,
    };
    Ok(Yearly {
        year,
        months,
        totals,
        per_vehicle: per_vehicle(pool, &whole).await?,
    })
}
