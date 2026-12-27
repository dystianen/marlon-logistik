mod common;

use armada::domain::taxes::{next_due, TaxKind};
use axum::http::{Method, StatusCode};
use chrono::NaiveDate;
use common::TestApp;
use serde_json::{json, Value};
use sqlx::PgPool;

fn d(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

async fn vehicle(app: &TestApp, c: &str, plate: &str) -> Value {
    let (status, v) = app
        .request(
            Method::POST,
            "/api/vehicles",
            Some(json!({"plate": plate, "kind": "Fuso", "year": 2019})),
            Some(c),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    v
}

async fn tax(app: &TestApp, c: &str, vid: &Value, kind: &str, due: &str) -> Value {
    let (status, t) = app
        .request(
            Method::POST,
            &format!("/api/vehicles/{vid}/taxes"),
            Some(json!({"kind": kind, "dueDate": due, "cost": 0})),
            Some(c),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{t}");
    t
}

#[sqlx::test(migrations = "./migrations")]
async fn create_and_get_vehicle(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = vehicle(&app, &c, "B 1234 XY").await;
    let (status, got) = app
        .request(
            Method::GET,
            &format!("/api/vehicles/{}", v["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(got["plate"], "B 1234 XY");
    assert_eq!(got["active"], true);
    assert_eq!(got["maintenances"], json!([]));
    assert_eq!(got["taxes"], json!([]));
}

#[sqlx::test(migrations = "./migrations")]
async fn duplicate_plate_ignores_spaces_and_case(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    vehicle(&app, &c, "B 1234 XY").await;
    let (status, body) = app
        .request(
            Method::POST,
            "/api/vehicles",
            Some(json!({"plate": "b1234xy"})),
            Some(&c),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Plat nomor sudah terdaftar");
}

#[sqlx::test(migrations = "./migrations")]
async fn maintenance_requires_description_and_nonnegative_cost(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = vehicle(&app, &c, "B 1").await;
    let path = format!("/api/vehicles/{}/maintenances", v["id"]);
    let (s1, _) = app
        .request(
            Method::POST,
            &path,
            Some(json!({"date": "2026-12-10", "description": "oli", "cost": -1})),
            Some(&c),
        )
        .await;
    assert_eq!(s1, StatusCode::UNPROCESSABLE_ENTITY);
    let (s2, _) = app
        .request(
            Method::POST,
            &path,
            Some(json!({"date": "2026-12-10", "description": "  ", "cost": 1})),
            Some(&c),
        )
        .await;
    assert_eq!(s2, StatusCode::UNPROCESSABLE_ENTITY);
    let (s3, m) = app
        .request(
            Method::POST,
            &path,
            Some(json!({"date": "2026-12-10", "description": "Ganti oli", "cost": 750000})),
            Some(&c),
        )
        .await;
    assert_eq!(s3, StatusCode::CREATED, "{m}");
    let (_, got) = app
        .request(
            Method::GET,
            &format!("/api/vehicles/{}", v["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(got["maintenances"][0]["cost"], 750000);
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_vehicle_with_maintenance_is_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = vehicle(&app, &c, "B 1").await;
    app.request(
        Method::POST,
        &format!("/api/vehicles/{}/maintenances", v["id"]),
        Some(json!({"date": "2026-12-10", "description": "oli", "cost": 1})),
        Some(&c),
    )
    .await;
    let (status, body) = app
        .request(
            Method::DELETE,
            &format!("/api/vehicles/{}", v["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Data masih dipakai oleh data lain");
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_unused_vehicle_ok(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = vehicle(&app, &c, "B 1").await;
    let (status, _) = app
        .request(
            Method::DELETE,
            &format!("/api/vehicles/{}", v["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[test]
fn next_due_rules() {
    assert_eq!(
        next_due(TaxKind::StnkTahunan, d("2026-03-10")),
        d("2027-03-10")
    );
    assert_eq!(
        next_due(TaxKind::Stnk5Tahunan, d("2026-03-10")),
        d("2031-03-10")
    );
    assert_eq!(next_due(TaxKind::Kir, d("2026-08-31")), d("2027-02-28"));
    assert_eq!(
        next_due(TaxKind::StnkTahunan, d("2028-02-29")),
        d("2029-02-28")
    );
    assert_eq!(next_due(TaxKind::Lainnya, d("2026-01-01")), d("2027-01-01"));
}

#[sqlx::test(migrations = "./migrations")]
async fn taxes_due_within_30_days(pool: PgPool) {
    let app = TestApp::new(pool).await; // today = 2026-12-15
    let c = app.login("a@x.id").await;
    let v = vehicle(&app, &c, "B 1").await;
    tax(&app, &c, &v["id"], "stnk_tahunan", "2026-12-10").await;
    tax(&app, &c, &v["id"], "kir", "2027-01-14").await;
    tax(&app, &c, &v["id"], "kir", "2027-01-15").await;
    let paid = tax(&app, &c, &v["id"], "lainnya", "2026-12-20").await;
    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/taxes/{}/pay", paid["id"]),
            Some(json!({"paidDate": "2026-12-14", "cost": 100})),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    let (status, due) = app
        .request(Method::GET, "/api/taxes/due", None, Some(&c))
        .await;
    assert_eq!(status, StatusCode::OK);
    let due = due.as_array().unwrap();
    assert_eq!(due.len(), 2, "{due:?}");
    assert_eq!(due[0]["dueDate"], "2026-12-10");
    assert_eq!(due[0]["daysLeft"], -5);
    assert_eq!(due[0]["vehicle"]["plate"], "B 1");
    assert_eq!(due[1]["dueDate"], "2027-01-14");
    assert_eq!(due[1]["daysLeft"], 30);
}

#[sqlx::test(migrations = "./migrations")]
async fn pay_tax_returns_suggestion(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = vehicle(&app, &c, "B 1").await;
    let t = tax(&app, &c, &v["id"], "kir", "2026-12-20").await;
    let (status, body) = app
        .request(
            Method::POST,
            &format!("/api/taxes/{}/pay", t["id"]),
            Some(json!({"paidDate": "2026-12-15", "cost": 350000})),
            Some(&c),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["tax"]["paidDate"], "2026-12-15");
    assert_eq!(body["tax"]["cost"], 350000);
    assert_eq!(body["suggestedNext"]["kind"], "kir");
    assert_eq!(body["suggestedNext"]["dueDate"], "2027-06-20");
}

#[sqlx::test(migrations = "./migrations")]
async fn vehicle_update_is_audited(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = vehicle(&app, &c, "B 1").await;
    let (status, _) = app
        .request(
            Method::PATCH,
            &format!("/api/vehicles/{}", v["id"]),
            Some(json!({"plate": "B 2", "kind": "Fuso", "year": 2019, "active": true})),
            Some(&c),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let row: (Value, Value) = sqlx::query_as(
        "SELECT before, after FROM audit_log WHERE entity = 'vehicle' AND action = 'update'",
    )
    .fetch_one(&app.pool)
    .await
    .unwrap();
    assert_eq!(row.0["plate"], "B 1");
    assert_eq!(row.1["plate"], "B 2");
}

#[sqlx::test(migrations = "./migrations")]
async fn list_filters_active(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = vehicle(&app, &c, "B 1").await;
    vehicle(&app, &c, "B 2").await;
    app.request(
        Method::PATCH,
        &format!("/api/vehicles/{}", v["id"]),
        Some(json!({"plate": "B 1", "active": false})),
        Some(&c),
    )
    .await;
    let (_, active) = app
        .request(Method::GET, "/api/vehicles?active=true", None, Some(&c))
        .await;
    assert_eq!(active.as_array().unwrap().len(), 1);
    let (_, all) = app
        .request(Method::GET, "/api/vehicles", None, Some(&c))
        .await;
    assert_eq!(all.as_array().unwrap().len(), 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn operational_vehicles_are_never_used_on_orders(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let (s, op) = app
        .request(
            Method::POST,
            "/api/vehicles",
            Some(json!({ "plate": "L 1 OP", "category": "operasional" })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{op}");
    assert_eq!(op["category"], "operasional");
    let lintas = common::make_vehicle(&app, &c, "L 2 LT").await;

    let body = |vehicle: &Value| {
        json!({
            "date": "2026-12-03", "vehicleId": vehicle, "customerName": "PT A",
            "items": [{ "name": "Semen", "qty": "1", "unit": "sak" }], "price": 1_000,
        })
    };
    let (s, e) = app
        .request(Method::POST, "/api/orders", Some(body(&op["id"])), Some(&c))
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        e["message"],
        "Kendaraan operasional tidak bisa dipakai untuk DO"
    );

    // Moving an existing DO onto it is refused too.
    let (_, o) = app
        .request(
            Method::POST,
            "/api/orders",
            Some(body(&json!(lintas))),
            Some(&c),
        )
        .await;
    let (s, _) = app
        .request(
            Method::PATCH,
            &format!("/api/orders/{}", o["id"]),
            Some(body(&op["id"])),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // A vehicle with DOs can't become operational.
    let (s, e) = app
        .request(
            Method::PATCH,
            &format!("/api/vehicles/{lintas}"),
            Some(json!({ "plate": "L 2 LT", "category": "operasional" })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        e["message"],
        "Kendaraan ini sudah punya DO, jadi tidak bisa diubah menjadi operasional"
    );

    // Leaving the category out keeps it; an unknown one is refused.
    let (_, v) = app
        .request(
            Method::PATCH,
            &format!("/api/vehicles/{}", op["id"]),
            Some(json!({ "plate": "L 1 OP", "kind": "Avanza" })),
            Some(&c),
        )
        .await;
    assert_eq!(v["category"], "operasional");
    let (s, _) = app
        .request(
            Method::POST,
            "/api/vehicles",
            Some(json!({ "plate": "L 3", "category": "pribadi" })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}
