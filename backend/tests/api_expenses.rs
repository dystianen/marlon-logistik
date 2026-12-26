mod common;

use axum::http::{Method, StatusCode};
use common::{make_vehicle, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

async fn categories(app: &TestApp, c: &str) -> Vec<Value> {
    let (_, v) = app
        .request(Method::GET, "/api/expense-categories", None, Some(c))
        .await;
    v.as_array().unwrap().clone()
}

async fn expense(app: &TestApp, c: &str, body: Value) -> (StatusCode, Value) {
    app.request(Method::POST, "/api/expenses", Some(body), Some(c))
        .await
}

#[sqlx::test(migrations = "./migrations")]
async fn default_categories_seeded(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let names: Vec<String> = categories(&app, &c)
        .await
        .iter()
        .map(|x| x["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        names,
        [
            "Gaji",
            "Sewa",
            "Listrik & Air",
            "Telepon & Internet",
            "Lainnya"
        ]
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn create_and_filter_by_month(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let gaji = categories(&app, &c).await[0]["id"].clone();
    let (s, e) = expense(&app, &c, json!({"date": "2026-12-31", "categoryId": gaji, "amount": 3_000_000, "description": "Gaji Desember"})).await;
    assert_eq!(s, StatusCode::CREATED, "{e}");
    assert_eq!(e["category"]["name"], "Gaji");
    expense(
        &app,
        &c,
        json!({"date": "2026-11-30", "categoryId": gaji, "amount": 1_000}),
    )
    .await;
    let (_, list) = app
        .request(
            Method::GET,
            "/api/expenses?from=2026-12-01&to=2026-12-31",
            None,
            Some(&c),
        )
        .await;
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(list["total"], 3_000_000);
    let (s, _) = expense(
        &app,
        &c,
        json!({"date": "2026-12-31", "categoryId": gaji, "amount": 0}),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, u) = app
        .request(
            Method::PATCH,
            &format!("/api/expenses/{}", e["id"]),
            Some(json!({"date": "2026-12-30", "categoryId": gaji, "amount": 2_500_000})),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(u["amount"], 2_500_000);
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/expenses/{}", e["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_used_category_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let sewa = categories(&app, &c).await[1]["id"].clone();
    expense(
        &app,
        &c,
        json!({"date": "2026-12-01", "categoryId": sewa, "amount": 1}),
    )
    .await;
    let (s, e) = app
        .request(
            Method::DELETE,
            &format!("/api/expense-categories/{sewa}"),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(e["message"], "Data masih dipakai oleh data lain");
}

#[sqlx::test(migrations = "./migrations")]
async fn duplicate_category_name_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let (s, _) = app
        .request(
            Method::POST,
            "/api/expense-categories",
            Some(json!({"name": "Solar"})),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, e) = app
        .request(
            Method::POST,
            "/api/expense-categories",
            Some(json!({"name": "gaji"})),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(e["message"], "Nama kategori sudah ada");
    let id = categories(&app, &c).await[0]["id"].clone();
    let (s, r) = app
        .request(
            Method::PATCH,
            &format!("/api/expense-categories/{id}"),
            Some(json!({"name": "Gaji Sopir"})),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r["name"], "Gaji Sopir");
}

#[sqlx::test(migrations = "./migrations")]
async fn expense_with_vehicle_is_listed_on_vehicle_filter(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let lain = categories(&app, &c).await[4]["id"].clone();
    expense(
        &app,
        &c,
        json!({"date": "2026-12-01", "categoryId": lain, "amount": 100, "vehicleId": v}),
    )
    .await;
    expense(
        &app,
        &c,
        json!({"date": "2026-12-01", "categoryId": lain, "amount": 200}),
    )
    .await;
    let (_, list) = app
        .request(
            Method::GET,
            &format!("/api/expenses?vehicleId={v}"),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(list["items"][0]["vehicle"]["plate"], "B 1");
    let (_, by_cat) = app
        .request(
            Method::GET,
            &format!("/api/expenses?categoryId={lain}"),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(by_cat["total"], 300);
}
