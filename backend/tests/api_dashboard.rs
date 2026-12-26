mod common;

use axum::http::{Method, StatusCode};
use common::{seed_december, TestApp};
use sqlx::PgPool;

#[sqlx::test(migrations = "./migrations")]
async fn dashboard_numbers(pool: PgPool) {
    let app = TestApp::new(pool).await; // today 2026-12-15
    let c = app.login("a@x.id").await;
    let d = seed_december(&app, &c).await;
    let (s, v) = app
        .request(Method::GET, "/api/dashboard", None, Some(&c))
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["monthProfit"], -800_000);
    assert_eq!(v["monthRevenue"], 9_000_000);
    assert_eq!(v["ordersOnRoad"], 1);
    assert_eq!(v["receivablesTotal"], 5_000_000);
    assert_eq!(v["receivablesCount"], 1);
    let taxes = v["taxesDue"].as_array().unwrap();
    assert_eq!(taxes.len(), 1);
    assert_eq!(taxes[0]["vehicle"]["id"], d.truck_a);
    let recent = v["recentOrders"].as_array().unwrap();
    assert_eq!(recent.len(), 4);
    assert_eq!(recent[0]["id"], d.do4);
}

#[sqlx::test(migrations = "./migrations")]
async fn dashboard_trend_and_breakdown(pool: PgPool) {
    let app = TestApp::new(pool).await; // today 2026-12-15
    let c = app.login("a@x.id").await;
    seed_december(&app, &c).await;
    let (_, v) = app
        .request(Method::GET, "/api/dashboard", None, Some(&c))
        .await;
    let trend = v["trend"].as_array().unwrap();
    assert_eq!(trend.len(), 6);
    assert_eq!(trend[0]["month"], "2026-07");
    assert_eq!(trend[5]["month"], "2026-12");
    assert_eq!(trend[5]["netProfit"], -800_000);
    assert_eq!(v["prevMonthProfit"], 9_000_000);
    let b = &v["costBreakdown"];
    assert_eq!(b["departure"], 4_000_000);
    assert_eq!(b["handling"], 750_000);
    assert_eq!(b["maintenance"], 750_000);
    assert_eq!(b["taxes"], 1_200_000);
    assert_eq!(b["expenses"], 3_100_000);
    assert_eq!(v["vehicleProfit"][0]["plate"], "B 1111 AA");
    assert_eq!(v["vehicleProfit"][0]["profit"], 4_000_000);
}
