mod common;

use axum::http::{Method, StatusCode};
use common::{make_vehicle, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

async fn operational(app: &TestApp, c: &str) -> i64 {
    let (s, v) = app
        .request(
            Method::POST,
            "/api/vehicles",
            Some(json!({ "plate": "L 7 OP", "category": "operasional" })),
            Some(c),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    v["id"].as_i64().unwrap()
}

async fn trip(app: &TestApp, c: &str, vehicle: i64, body: Value) -> (StatusCode, Value) {
    app.request(
        Method::POST,
        &format!("/api/vehicles/{vehicle}/trips"),
        Some(body),
        Some(c),
    )
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn trip_crud_listed_on_vehicle_and_audited(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = operational(&app, &c).await;

    let (s, t) = trip(
        &app,
        &c,
        v,
        json!({ "date": "2026-12-10", "destination": " Gresik ", "amount": 300_000 }),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{t}");
    assert_eq!(t["destination"], "Gresik");

    let (s, t2) = app
        .request(
            Method::PATCH,
            &format!("/api/trips/{}", t["id"]),
            Some(json!({ "date": "2026-12-11", "destination": "Tuban", "amount": 350_000, "notes": "Antar sparepart" })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{t2}");

    let (_, detail) = app
        .request(Method::GET, &format!("/api/vehicles/{v}"), None, Some(&c))
        .await;
    assert_eq!(detail["trips"][0]["destination"], "Tuban");
    assert_eq!(detail["trips"][0]["amount"], 350_000);

    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/trips/{}", t["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let n: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE entity = 'operational_trip'")
            .fetch_one(&app.pool)
            .await
            .unwrap();
    assert_eq!(n, 3);
}

#[sqlx::test(migrations = "./migrations")]
async fn trip_rules(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let lintas = make_vehicle(&app, &c, "B 1").await;
    let op = operational(&app, &c).await;
    let ok = json!({ "date": "2026-12-10", "destination": "Gresik", "amount": 1 });

    let (s, body) = trip(&app, &c, lintas, ok.clone()).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body["message"].as_str().unwrap().contains("operasional"));
    let (s, _) = trip(&app, &c, 9999, ok.clone()).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = trip(
        &app,
        &c,
        op,
        json!({ "date": "2026-12-10", "destination": " ", "amount": 1 }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = trip(
        &app,
        &c,
        op,
        json!({ "date": "2026-12-10", "destination": "X", "amount": -1 }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // With uang jalan recorded, the vehicle stays operational.
    let (s, _) = trip(&app, &c, op, ok).await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, body) = app
        .request(
            Method::PATCH,
            &format!("/api/vehicles/{op}"),
            Some(json!({ "plate": "L 7 OP", "category": "lintas" })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body["message"].as_str().unwrap().contains("uang jalan"));
}

#[sqlx::test(migrations = "./migrations")]
async fn trips_count_as_costs_in_reports(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let op = operational(&app, &c).await;
    for (date, amount) in [
        ("2026-12-03", 200_000),
        ("2026-12-20", 300_000),
        ("2026-11-30", 99),
    ] {
        let (s, _) = trip(
            &app,
            &c,
            op,
            json!({ "date": date, "destination": "Gresik", "amount": amount }),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED);
    }
    let get = |p: &'static str| {
        let app = &app;
        let c = c.clone();
        async move { app.request(Method::GET, p, None, Some(&c)).await.1 }
    };

    let pl = get("/api/reports/profit-loss?month=2026-12").await;
    assert_eq!(pl["trips"], 500_000);
    assert_eq!(pl["netProfit"], -500_000);

    let rows = get("/api/reports/vehicles?month=2026-12").await;
    assert_eq!(rows[0]["expenses"], 500_000);
    assert_eq!(rows[0]["profit"], -500_000);

    let sp = get("/api/reports/spending?month=2026-12").await;
    let g = &sp["expenses"]["byCategory"][0];
    assert_eq!(g["name"], "Uang jalan operasional");
    assert_eq!(g["total"], 500_000);
    assert_eq!(g["items"][0]["description"], "Ke Gresik");
    assert_eq!(sp["expenses"]["total"], 500_000);

    let y = get("/api/reports/yearly?year=2026").await;
    assert_eq!(y["months"][11]["expenses"], 500_000);
    assert_eq!(y["months"][10]["expenses"], 99);
    assert_eq!(y["totals"]["netProfit"], -500_099);
}

#[sqlx::test(migrations = "./migrations")]
async fn dashboard_costs_split_by_vehicle_category(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.set_now(chrono::TimeZone::with_ymd_and_hms(&chrono::Utc, 2026, 12, 15, 3, 0, 0).unwrap());
    let c = app.login("a@x.id").await;
    let op = operational(&app, &c).await;
    let lintas = make_vehicle(&app, &c, "B 1").await;
    common::make_order(&app, &c, lintas, "2026-12-05", 1_000_000, 200_000, 50_000).await;
    trip(
        &app,
        &c,
        op,
        json!({ "date": "2026-12-06", "destination": "Gresik", "amount": 300_000 }),
    )
    .await;
    for (v, cost) in [(lintas, 100_000), (op, 40_000)] {
        app.request(
            Method::POST,
            &format!("/api/vehicles/{v}/maintenances"),
            Some(json!({ "date": "2026-12-07", "description": "Servis", "cost": cost })),
            Some(&c),
        )
        .await;
    }
    // An expense not tied to a vehicle only counts under "Semua".
    let cat: i64 = sqlx::query_scalar("SELECT id FROM expense_categories LIMIT 1")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    let (s, b) = app
        .request(
            Method::POST,
            "/api/expenses",
            Some(json!({ "date": "2026-12-08", "categoryId": cat, "amount": 70_000 })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{b}");

    let get = |q: &'static str| {
        let app = &app;
        let c = c.clone();
        async move {
            app.request(
                Method::GET,
                &format!("/api/dashboard/costs{q}"),
                None,
                Some(&c),
            )
            .await
        }
    };
    let (_, all) = get("").await;
    assert_eq!(all["revenue"], 1_000_000);
    assert_eq!(all["costBreakdown"]["maintenance"], 140_000);
    assert_eq!(all["costBreakdown"]["expenses"], 70_000);
    assert_eq!(
        all["profit"],
        1_000_000 - 250_000 - 140_000 - 70_000 - 300_000
    );

    let (_, l) = get("?category=lintas").await;
    assert_eq!(l["revenue"], 1_000_000);
    assert_eq!(l["costBreakdown"]["departure"], 200_000);
    assert_eq!(l["costBreakdown"]["maintenance"], 100_000);
    assert_eq!(l["costBreakdown"]["expenses"], 0);
    assert_eq!(l["costBreakdown"]["trips"], 0);
    assert_eq!(l["profit"], 1_000_000 - 250_000 - 100_000);

    let (_, o) = get("?category=operasional").await;
    assert_eq!(o["revenue"], 0);
    assert_eq!(o["costBreakdown"]["departure"], 0);
    assert_eq!(o["costBreakdown"]["maintenance"], 40_000);
    assert_eq!(o["costBreakdown"]["trips"], 300_000);
    assert_eq!(o["profit"], -340_000);

    let (s, _) = get("?category=pribadi").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // Every vehicle is listed with its category, so the app can filter.
    let (_, d) = app
        .request(Method::GET, "/api/dashboard", None, Some(&c))
        .await;
    let cats: Vec<&str> = d["vehicleProfit"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["category"].as_str().unwrap())
        .collect();
    assert!(cats.contains(&"lintas") && cats.contains(&"operasional"));
}
