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

#[derive(serde::Deserialize)]
pub struct YearQuery {
    year: Option<i32>,
}

pub async fn yearly(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(q): ApiQuery<YearQuery>,
) -> AppResult<Json<reports::Yearly>> {
    use chrono::Datelike;
    let year = q.year.unwrap_or_else(|| state.today().year());
    Ok(Json(reports::yearly(&state.pool, year).await?))
}

pub async fn spending(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(q): ApiQuery<PeriodQuery>,
) -> AppResult<Json<Spending>> {
    let p = Period::parse(&q, state.today())?;
    Ok(Json(reports::spending(&state.pool, &p).await?))
}

#[derive(serde::Deserialize)]
pub struct ExportQuery {
    report: Option<String>,
    year: Option<String>,
    #[serde(flatten)]
    period: PeriodQuery,
}

pub async fn export_xlsx(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(q): ApiQuery<ExportQuery>,
) -> AppResult<axum::response::Response> {
    use axum::{http::header, response::IntoResponse};

    use crate::{
        domain::settings,
        error::validation,
        export::{self, xlsx::ReportSheet},
    };

    let p = Period::parse(&q.period, state.today())?;
    let pool = &state.pool;
    let today = state.today();
    let kind = q.report.as_deref().unwrap_or("all");
    let (slug, sheets) = match kind {
        "profit-loss" => (
            "laba-rugi",
            vec![ReportSheet::ProfitLoss(
                reports::profit_loss(pool, &p).await?,
            )],
        ),
        "vehicles" => (
            "per-truk",
            vec![ReportSheet::Vehicles(reports::per_vehicle(pool, &p).await?)],
        ),
        "orders" => (
            "daftar-do",
            vec![ReportSheet::Orders(reports::orders(pool, &p).await?)],
        ),
        "receivables" => (
            "piutang",
            vec![ReportSheet::Receivables(
                payments::receivables(pool, today).await?,
            )],
        ),
        "spending" => (
            "pengeluaran",
            vec![ReportSheet::Spending(reports::spending(pool, &p).await?)],
        ),
        "all" => (
            "semua",
            vec![
                ReportSheet::ProfitLoss(reports::profit_loss(pool, &p).await?),
                ReportSheet::Vehicles(reports::per_vehicle(pool, &p).await?),
                ReportSheet::Orders(reports::orders(pool, &p).await?),
                ReportSheet::Receivables(payments::receivables(pool, today).await?),
                ReportSheet::Spending(reports::spending(pool, &p).await?),
            ],
        ),
        "yearly" => {
            use chrono::Datelike;
            let year = match q.year.as_deref() {
                Some(y) => y.parse().map_err(|_| validation("Tahun tidak valid"))?,
                None => today.year(),
            };
            let y = reports::yearly(pool, year).await?;
            let settings = settings::get(pool).await?;
            let bytes = export::xlsx::workbook(&[ReportSheet::Yearly(y)], &settings, &p, today)?;
            let disposition = format!("attachment; filename=\"Armada-tahunan-{year}.xlsx\"");
            return Ok((
                [
                    (header::CONTENT_TYPE, export::CONTENT_TYPE.to_string()),
                    (header::CONTENT_DISPOSITION, disposition),
                ],
                bytes,
            )
                .into_response());
        }
        _ => return Err(validation("Jenis laporan tidak dikenal")),
    };
    let settings = settings::get(pool).await?;
    let bytes = export::xlsx::workbook(&sheets, &settings, &p, today)?;
    let is_month = p.from.format("%d").to_string() == "01"
        && p.from
            .checked_add_months(chrono::Months::new(1))
            .and_then(|d| d.pred_opt())
            == Some(p.to);
    let label = if is_month {
        p.from.format("%Y-%m").to_string()
    } else {
        format!("{}_{}", p.from, p.to)
    };
    let disposition = format!("attachment; filename=\"Armada-{slug}-{label}.xlsx\"");
    Ok((
        [
            (header::CONTENT_TYPE, export::CONTENT_TYPE.to_string()),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        bytes,
    )
        .into_response())
}
