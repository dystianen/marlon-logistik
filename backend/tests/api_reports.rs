mod common;

use axum::http::{Method, StatusCode};
use common::{seed_december, TestApp};
use serde_json::Value;
use sqlx::PgPool;

async fn report(app: &TestApp, c: &str, path: &str) -> Value {
    let (s, v) = app.request(Method::GET, path, None, Some(c)).await;
    assert_eq!(s, StatusCode::OK, "{path}: {v}");
    v
}

#[sqlx::test(migrations = "./migrations")]
async fn profit_loss_december(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    seed_december(&app, &c).await;
    let pl = report(&app, &c, "/api/reports/profit-loss?month=2026-12").await;
    assert_eq!(pl["revenue"], 9_000_000);
    assert_eq!(pl["doCosts"]["departure"], 4_000_000);
    assert_eq!(pl["doCosts"]["loading"], 500_000);
    assert_eq!(pl["doCosts"]["unloading"], 250_000);
    assert_eq!(pl["doCosts"]["total"], 4_750_000);
    assert_eq!(pl["grossProfit"], 4_250_000);
    assert_eq!(pl["maintenance"], 750_000);
    assert_eq!(pl["taxes"], 1_200_000);
    assert_eq!(pl["expenses"], 3_100_000);
    assert_eq!(pl["netProfit"], -800_000);
    assert_eq!(pl["orderCount"], 2);
    assert_eq!(pl["provisionalCount"], 1);
    assert_eq!(pl["period"]["from"], "2026-12-01");
    assert_eq!(pl["period"]["to"], "2026-12-31");
}

#[sqlx::test(migrations = "./migrations")]
async fn default_period_is_current_month(pool: PgPool) {
    let app = TestApp::new(pool).await; // today 2026-12-15
    let c = app.login("a@x.id").await;
    seed_december(&app, &c).await;
    let pl = report(&app, &c, "/api/reports/profit-loss").await;
    assert_eq!(pl["netProfit"], -800_000);
}

#[sqlx::test(migrations = "./migrations")]
async fn per_vehicle_december(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let d = seed_december(&app, &c).await;
    let rows = report(&app, &c, "/api/reports/vehicles?month=2026-12").await;
    let rows = rows.as_array().unwrap();
    let row = |id: i64| rows.iter().find(|r| r["vehicleId"] == id).unwrap().clone();
    let a = row(d.truck_a);
    assert_eq!(a["orderCount"], 2);
    assert_eq!(a["revenue"], 9_000_000);
    assert_eq!(a["doCosts"], 4_250_000);
    assert_eq!(a["maintenance"], 750_000);
    assert_eq!(a["profit"], 4_000_000);
    let b = row(d.truck_b);
    assert_eq!(b["orderCount"], 0);
    assert_eq!(b["doCosts"], 500_000);
    assert_eq!(b["taxes"], 1_200_000);
    assert_eq!(b["expenses"], 100_000);
    assert_eq!(b["profit"], -1_800_000);
}

#[sqlx::test(migrations = "./migrations")]
async fn vehicles_reconcile_with_net(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    seed_december(&app, &c).await;
    let rows = report(&app, &c, "/api/reports/vehicles?month=2026-12").await;
    let sum: i64 = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["profit"].as_i64().unwrap())
        .sum();
    assert_eq!(sum, 2_200_000);
    let pl = report(&app, &c, "/api/reports/profit-loss?month=2026-12").await;
    assert_eq!(sum - 3_000_000, pl["netProfit"].as_i64().unwrap());
}

#[sqlx::test(migrations = "./migrations")]
async fn period_boundaries_inclusive(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    seed_december(&app, &c).await;
    let pl = report(
        &app,
        &c,
        "/api/reports/profit-loss?from=2026-12-31&to=2026-12-31",
    )
    .await;
    assert_eq!(pl["expenses"], 3_000_000);
    assert_eq!(pl["revenue"], 0);
    let nov = report(
        &app,
        &c,
        "/api/reports/profit-loss?from=2026-11-28&to=2026-11-28",
    )
    .await;
    assert_eq!(nov["revenue"], 9_000_000);
}

#[sqlx::test(migrations = "./migrations")]
async fn bad_period_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    for q in [
        "month=2026-13",
        "month=abc",
        "from=2026-12-31&to=2026-12-01",
        "from=2025-01-01&to=2026-12-31",
        "from=2026-12-01",
    ] {
        let (s, _) = app
            .request(
                Method::GET,
                &format!("/api/reports/profit-loss?{q}"),
                None,
                Some(&c),
            )
            .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{q}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn orders_and_spending_and_receivables(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let d = seed_december(&app, &c).await;
    let orders = report(&app, &c, "/api/reports/orders?month=2026-12").await;
    let ids: Vec<i64> = orders
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids.len(), 3);
    assert!(ids.contains(&d.do1) && ids.contains(&d.do2) && ids.contains(&d.do3));
    assert!(!ids.contains(&d.do4));
    let sp = report(&app, &c, "/api/reports/spending?month=2026-12").await;
    assert_eq!(sp["maintenance"]["total"], 750_000);
    assert_eq!(sp["maintenance"]["items"][0]["plate"], "B 1111 AA");
    assert_eq!(sp["taxes"]["total"], 1_200_000);
    assert_eq!(sp["taxes"]["items"].as_array().unwrap().len(), 1);
    assert_eq!(sp["expenses"]["total"], 3_100_000);
    let cats = sp["expenses"]["byCategory"].as_array().unwrap();
    assert_eq!(cats.len(), 2);
    assert_eq!(cats[0]["name"], "Gaji");
    assert_eq!(cats[0]["total"], 3_000_000);
    let rec = report(&app, &c, "/api/reports/receivables").await;
    assert_eq!(rec["total"], 5_000_000);
}

#[sqlx::test(migrations = "./migrations")]
async fn yearly_december_matches_monthly(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    seed_december(&app, &c).await;
    let y = report(&app, &c, "/api/reports/yearly?year=2026").await;
    let months = y["months"].as_array().unwrap();
    assert_eq!(months.len(), 12);
    assert_eq!(months[0]["month"], "2026-01");
    assert_eq!(months[11]["netProfit"], -800_000);
    assert_eq!(months[10]["revenue"], 9_000_000);
    assert_eq!(y["totals"]["revenue"], 18_000_000);
    assert_eq!(y["totals"]["month"], "total");
    assert_eq!(y["totals"]["netProfit"], 8_200_000);
    assert_eq!(y["year"], 2026);
    assert!(!y["perVehicle"].as_array().unwrap().is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn yearly_bad_year_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let (s, _) = app
        .request(Method::GET, "/api/reports/yearly?year=1999", None, Some(&c))
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let y = report(&app, &c, "/api/reports/yearly").await;
    assert_eq!(y["year"], 2026);
}
