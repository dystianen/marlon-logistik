mod common;

use axum::http::{Method, StatusCode};
use common::{make_order, make_vehicle, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;
use std::collections::HashSet;

async fn page(app: &TestApp, c: &str, query: &str) -> Value {
    let (s, v) = app
        .request(
            Method::GET,
            &format!("/api/orders/page?{query}"),
            None,
            Some(c),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    v
}

fn ids(v: &Value) -> Vec<i64> {
    v["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["id"].as_i64().unwrap())
        .collect()
}

fn cursor(v: &Value) -> String {
    v["nextCursor"].as_str().unwrap().to_string()
}

async fn seed(app: &TestApp, c: &str, n: usize, same_date: bool) -> i64 {
    let v = make_vehicle(app, c, "B 1").await;
    for i in 0..n {
        let day = if same_date { 10 } else { 1 + (i % 28) };
        make_order(
            app,
            c,
            v,
            &format!("2026-11-{day:02}"),
            1_000_000,
            300_000,
            0,
        )
        .await;
    }
    v
}

#[sqlx::test(migrations = "./migrations")]
async fn pages_cover_all_rows_once(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    seed(&app, &c, 65, false).await;
    let p1 = page(&app, &c, "limit=30").await;
    let p2 = page(&app, &c, &format!("limit=30&cursor={}", cursor(&p1))).await;
    let p3 = page(&app, &c, &format!("limit=30&cursor={}", cursor(&p2))).await;
    assert_eq!(
        (ids(&p1).len(), ids(&p2).len(), ids(&p3).len()),
        (30, 30, 5)
    );
    assert!(p3["nextCursor"].is_null());
    let all: HashSet<i64> = [ids(&p1), ids(&p2), ids(&p3)]
        .concat()
        .into_iter()
        .collect();
    assert_eq!(all.len(), 65);
}

#[sqlx::test(migrations = "./migrations")]
async fn same_date_rows_all_returned(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    seed(&app, &c, 35, true).await;
    let p1 = page(&app, &c, "limit=30").await;
    let p2 = page(&app, &c, &format!("limit=30&cursor={}", cursor(&p1))).await;
    assert_eq!(ids(&p2).len(), 5);
    let all: HashSet<i64> = [ids(&p1), ids(&p2)].concat().into_iter().collect();
    assert_eq!(all.len(), 35);
}

#[sqlx::test(migrations = "./migrations")]
async fn new_order_does_not_shift_pages(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = seed(&app, &c, 40, false).await;
    let p1 = page(&app, &c, "limit=30").await;
    make_order(&app, &c, v, "2026-12-20", 1_000_000, 0, 0).await;
    let p2 = page(&app, &c, &format!("limit=30&cursor={}", cursor(&p1))).await;
    let first: HashSet<i64> = ids(&p1).into_iter().collect();
    assert!(ids(&p2).iter().all(|id| !first.contains(id)));
    assert_eq!(ids(&p2).len(), 10);
}

#[sqlx::test(migrations = "./migrations")]
async fn summary_covers_all_pages(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = seed(&app, &c, 64, false).await;
    let o = make_order(&app, &c, v, "2026-11-05", 2_000_000, 500_000, 0).await;
    app.request(
        Method::POST,
        &format!("/api/orders/{}/cancel", o["id"]),
        Some(json!({"reason": "x"})),
        Some(&c),
    )
    .await;
    let p = page(&app, &c, "limit=30").await;
    assert_eq!(p["summary"]["count"], 65);
    assert_eq!(p["summary"]["profit"], 64 * 700_000);
    let f = page(&app, &c, "limit=30&status=batal").await;
    assert_eq!(f["summary"]["count"], 1);
    assert_eq!(f["summary"]["profit"], 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn bad_cursor_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    for bad in ["abc", "2026-13-01_5", "2026-01-01_x"] {
        let (s, _) = app
            .request(
                Method::GET,
                &format!("/api/orders/page?cursor={bad}"),
                None,
                Some(&c),
            )
            .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn expenses_paged_total_is_whole_filter(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let (_, cats) = app
        .request(Method::GET, "/api/expense-categories", None, Some(&c))
        .await;
    let cat = cats[0]["id"].clone();
    for i in 0..40 {
        app.request(
            Method::POST,
            "/api/expenses",
            Some(json!({"date": format!("2026-11-{:02}", 1 + i % 28), "categoryId": cat, "amount": 1000 + i})),
            Some(&c),
        )
        .await;
    }
    let (_, p1) = app
        .request(Method::GET, "/api/expenses?limit=30", None, Some(&c))
        .await;
    assert_eq!(p1["items"].as_array().unwrap().len(), 30);
    assert_eq!(p1["count"], 40);
    assert_eq!(p1["total"], (0..40).map(|i| 1000 + i).sum::<i64>());
    let next = p1["nextCursor"].as_str().unwrap();
    let (_, p2) = app
        .request(
            Method::GET,
            &format!("/api/expenses?limit=30&cursor={next}"),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(p2["items"].as_array().unwrap().len(), 10);
    assert!(p2["nextCursor"].is_null());
    let (_, all) = app
        .request(Method::GET, "/api/expenses", None, Some(&c))
        .await;
    assert_eq!(all["items"].as_array().unwrap().len(), 40);
}

#[sqlx::test(migrations = "./migrations")]
async fn numeric_and_boolean_filters_apply(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v1 = seed(&app, &c, 3, false).await;
    let v2 = make_vehicle(&app, &c, "B 2").await;
    make_order(&app, &c, v2, "2026-11-02", 1_000_000, 0, 0).await;
    let p = page(&app, &c, &format!("vehicleId={v2}&limit=30")).await;
    assert_eq!(p["summary"]["count"], 1);
    let p = page(&app, &c, &format!("vehicleId={v1}&shortage=true")).await;
    assert_eq!(p["summary"]["count"], 0);
}
