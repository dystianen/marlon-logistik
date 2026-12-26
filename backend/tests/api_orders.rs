mod common;

use armada::domain::orders::{derive_status, payment_status, DoStatus, PaymentStatus};
use axum::http::{Method, StatusCode};
use common::{make_order, make_vehicle, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

fn order_body(vehicle_id: i64, date: &str) -> Value {
    json!({
        "date": date,
        "vehicleId": vehicle_id,
        "customerName": "PT Maju Jaya",
        "items": [{ "name": "Semen", "qty": "12.5", "unit": "ton" }],
        "price": 1000,
        "departureCost": 0,
        "loadingFee": 0,
    })
}

#[test]
fn derive_status_table() {
    assert_eq!(derive_status("dibuat", false, 0, 100), DoStatus::Dibuat);
    assert_eq!(
        derive_status("berangkat", true, 50, 100),
        DoStatus::Diterima
    );
    assert_eq!(derive_status("berangkat", true, 100, 100), DoStatus::Lunas);
    assert_eq!(derive_status("batal", false, 0, 100), DoStatus::Batal);
    assert_eq!(
        derive_status("berangkat", false, 100, 100),
        DoStatus::Berangkat
    );
}

#[test]
fn payment_status_table() {
    assert_eq!(payment_status(0, 100), PaymentStatus::Belum);
    assert_eq!(payment_status(40, 100), PaymentStatus::Sebagian);
    assert_eq!(payment_status(100, 100), PaymentStatus::Lunas);
}

#[sqlx::test(migrations = "./migrations")]
async fn numbers_are_sequential_per_month(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let a = make_order(&app, &c, v, "2026-12-03", 1000, 0, 0).await;
    let b = make_order(&app, &c, v, "2026-12-03", 1000, 0, 0).await;
    let j = make_order(&app, &c, v, "2027-01-02", 1000, 0, 0).await;
    assert_eq!(a["number"], "DO-2612-001");
    assert_eq!(b["number"], "DO-2612-002");
    assert_eq!(j["number"], "DO-2701-001");
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_creates_get_unique_numbers(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let futs = (0..10).map(|_| {
        app.request(
            Method::POST,
            "/api/orders",
            Some(order_body(v, "2026-12-03")),
            Some(&c),
        )
    });
    let results = futures::future::join_all(futs).await;
    let mut numbers: Vec<String> = results
        .iter()
        .map(|(s, o)| {
            assert_eq!(*s, StatusCode::CREATED, "{o}");
            o["number"].as_str().unwrap().to_string()
        })
        .collect();
    numbers.sort();
    numbers.dedup();
    assert_eq!(numbers.len(), 10);
}

#[sqlx::test(migrations = "./migrations")]
async fn manual_duplicate_number_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let mut body = order_body(v, "2026-12-03");
    body["number"] = json!("DO-MANUAL-1");
    let (s1, o) = app
        .request(Method::POST, "/api/orders", Some(body.clone()), Some(&c))
        .await;
    assert_eq!(s1, StatusCode::CREATED);
    assert_eq!(o["number"], "DO-MANUAL-1");
    let (s2, e) = app
        .request(Method::POST, "/api/orders", Some(body), Some(&c))
        .await;
    assert_eq!(s2, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(e["message"], "Nomor DO sudah dipakai");
}

#[sqlx::test(migrations = "./migrations")]
async fn create_with_new_customer_name_creates_customer(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let a = make_order(&app, &c, v, "2026-12-03", 1000, 0, 0).await;
    let (_, customers) = app
        .request(Method::GET, "/api/customers", None, Some(&c))
        .await;
    assert_eq!(customers.as_array().unwrap().len(), 1);
    assert_eq!(customers[0]["name"], "PT Maju Jaya");
    let mut body = order_body(v, "2026-12-04");
    body["customerName"] = json!("pt maju jaya");
    let (_, b) = app
        .request(Method::POST, "/api/orders", Some(body), Some(&c))
        .await;
    assert_eq!(a["customer"]["id"], b["customer"]["id"]);
}

#[sqlx::test(migrations = "./migrations")]
async fn profit_before_receipt_is_provisional(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 2_000_000, 300_000).await;
    assert_eq!(o["profit"], 2_700_000);
    assert_eq!(o["profitFinal"], false);
    assert_eq!(o["status"], "dibuat");
    assert_eq!(o["paymentStatus"], "belum");
    assert_eq!(o["vehicle"]["plate"], "B 1");
    assert_eq!(o["items"][0]["qty"], "100.00");
}

#[sqlx::test(migrations = "./migrations")]
async fn depart_then_cancel_rules(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 2_000_000, 300_000).await;
    let id = &o["id"];
    let (s1, d) = app
        .request(
            Method::POST,
            &format!("/api/orders/{id}/depart"),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s1, StatusCode::OK);
    assert_eq!(d["status"], "berangkat");
    let (s2, _) = app
        .request(
            Method::POST,
            &format!("/api/orders/{id}/depart"),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s2, StatusCode::UNPROCESSABLE_ENTITY);
    let (s3, _) = app
        .request(
            Method::POST,
            &format!("/api/orders/{id}/cancel"),
            Some(json!({"reason": " "})),
            Some(&c),
        )
        .await;
    assert_eq!(s3, StatusCode::UNPROCESSABLE_ENTITY);
    let (s4, x) = app
        .request(
            Method::POST,
            &format!("/api/orders/{id}/cancel"),
            Some(json!({"reason": "Customer batal"})),
            Some(&c),
        )
        .await;
    assert_eq!(s4, StatusCode::OK);
    assert_eq!(x["status"], "batal");
    assert_eq!(x["cancelReason"], "Customer batal");
    assert_eq!(x["profit"], -2_300_000);
    let mut body = order_body(v, "2026-12-03");
    body["vehicleId"] = json!(v);
    let (s5, _) = app
        .request(
            Method::PATCH,
            &format!("/api/orders/{id}"),
            Some(body),
            Some(&c),
        )
        .await;
    assert_eq!(s5, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn inactive_vehicle_rejected(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    app.request(
        Method::PATCH,
        &format!("/api/vehicles/{v}"),
        Some(json!({"plate": "B 1", "active": false})),
        Some(&c),
    )
    .await;
    let (s, e) = app
        .request(
            Method::POST,
            "/api/orders",
            Some(order_body(v, "2026-12-03")),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(e["message"], "Truk tidak aktif");
}

#[sqlx::test(migrations = "./migrations")]
async fn zero_items_rejected(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let mut body = order_body(v, "2026-12-03");
    body["items"] = json!([]);
    let (s, _) = app
        .request(Method::POST, "/api/orders", Some(body), Some(&c))
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let mut body = order_body(v, "2026-12-03");
    body["items"] = json!([{ "name": "Semen", "qty": "0", "unit": "sak" }]);
    let (s, _) = app
        .request(Method::POST, "/api/orders", Some(body), Some(&c))
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let mut body = order_body(v, "2026-12-03");
    body["items"] = json!([{ "name": "Semen", "qty": "1.234", "unit": "sak" }]);
    let (s, _) = app
        .request(Method::POST, "/api/orders", Some(body), Some(&c))
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_customer_with_orders_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 1000, 0, 0).await;
    let (s, e) = app
        .request(
            Method::DELETE,
            &format!("/api/customers/{}", o["customer"]["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(e["message"], "Data masih dipakai oleh data lain");
}

#[sqlx::test(migrations = "./migrations")]
async fn update_replaces_items_and_list_filters(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 1000, 0, 0).await;
    make_order(&app, &c, v, "2026-11-03", 1000, 0, 0).await;
    let mut body = order_body(v, "2026-12-03");
    body["items"] = json!([
        { "name": "Besi", "qty": "50", "unit": "batang" },
        { "name": "Pasir", "qty": "2,5", "unit": "m3" }
    ]);
    body["price"] = json!(2000);
    let (s, u) = app
        .request(
            Method::PATCH,
            &format!("/api/orders/{}", o["id"]),
            Some(body),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{u}");
    assert_eq!(u["number"], o["number"]);
    assert_eq!(u["items"].as_array().unwrap().len(), 2);
    assert_eq!(u["items"][1]["qty"], "2.50");
    assert_eq!(u["price"], 2000);
    let (_, dec) = app
        .request(
            Method::GET,
            "/api/orders?from=2026-12-01&to=2026-12-31",
            None,
            Some(&c),
        )
        .await;
    assert_eq!(dec.as_array().unwrap().len(), 1);
    let (_, q) = app
        .request(Method::GET, "/api/orders?q=maju", None, Some(&c))
        .await;
    assert_eq!(q.as_array().unwrap().len(), 2);
    let (_, st) = app
        .request(Method::GET, "/api/orders?status=berangkat", None, Some(&c))
        .await;
    assert_eq!(st.as_array().unwrap().len(), 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_order_is_audited(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 1000, 0, 0).await;
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/orders/{}", o["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let before: Value = sqlx::query_scalar(
        "SELECT before FROM audit_log WHERE entity = 'order' AND action = 'delete'",
    )
    .fetch_one(&app.pool)
    .await
    .unwrap();
    assert_eq!(before["number"], o["number"]);
    assert_eq!(before["items"][0]["name"], "Semen");
}
