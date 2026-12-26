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
