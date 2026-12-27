mod common;

use axum::http::{Method, StatusCode};
use common::{make_order, make_vehicle, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

async fn deposit(
    app: &TestApp,
    c: &str,
    customer: i64,
    amount: i64,
    date: &str,
) -> (StatusCode, Value) {
    app.request(
        Method::POST,
        &format!("/api/customers/{customer}/deposits"),
        Some(json!({ "date": date, "amount": amount, "method": "transfer" })),
        Some(c),
    )
    .await
}

async fn receive(app: &TestApp, c: &str, order_id: &Value, date: &str) {
    let (s, r) = app
        .request(
            Method::PUT,
            &format!("/api/orders/{order_id}/receipt"),
            Some(json!({ "date": date, "receiverName": "Budi", "unloadingFee": 0 })),
            Some(c),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{r}");
}

async fn order(app: &TestApp, c: &str, id: &Value) -> Value {
    app.request(Method::GET, &format!("/api/orders/{id}"), None, Some(c))
        .await
        .1
}

async fn summary(app: &TestApp, c: &str, customer: i64) -> Value {
    let (s, v) = app
        .request(
            Method::GET,
            &format!("/api/customers/{customer}/deposits"),
            None,
            Some(c),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    v
}

fn customer_of(o: &Value) -> i64 {
    o["customer"]["id"].as_i64().unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn receiving_pays_from_deposit_automatically(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    let cust = customer_of(&o);
    let (s, d) = deposit(&app, &c, cust, 8_000_000, "2026-12-01").await;
    assert_eq!(s, StatusCode::CREATED, "{d}");

    // Not received yet: the deposit is untouched.
    assert_eq!(order(&app, &c, &o["id"]).await["paid"], 0);
    assert_eq!(summary(&app, &c, cust).await["balance"], 8_000_000);

    receive(&app, &c, &o["id"], "2026-12-05").await;
    let got = order(&app, &c, &o["id"]).await;
    assert_eq!(got["paid"], 5_000_000);
    assert_eq!(got["status"], "lunas");
    let sum = summary(&app, &c, cust).await;
    assert_eq!(sum["balance"], 3_000_000);
    assert_eq!(sum["totalUsed"], 5_000_000);
    assert_eq!(sum["uses"][0]["doNumber"], got["number"]);
    assert_eq!(sum["uses"][0]["date"], "2026-12-05");

    // The customer list shows the balance too.
    let (_, list) = app
        .request(Method::GET, "/api/customers", None, Some(&c))
        .await;
    assert_eq!(list[0]["depositBalance"], 3_000_000);

    // The automatic payment is audited.
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_log WHERE entity = 'payment' AND action = 'create' AND after->>'method' = 'deposit'",
    )
    .fetch_one(&app.pool)
    .await
    .unwrap();
    assert_eq!(n, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn small_deposit_pays_part_and_editing_receipt_does_not_pay_twice(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    let cust = customer_of(&o);
    deposit(&app, &c, cust, 2_000_000, "2026-12-01").await;
    receive(&app, &c, &o["id"], "2026-12-05").await;
    let got = order(&app, &c, &o["id"]).await;
    assert_eq!(got["paid"], 2_000_000);
    assert_eq!(got["status"], "diterima");
    receive(&app, &c, &o["id"], "2026-12-06").await;
    assert_eq!(order(&app, &c, &o["id"]).await["paid"], 2_000_000);
    assert_eq!(summary(&app, &c, cust).await["balance"], 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn new_deposit_pays_open_receivables_oldest_first(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let a = make_order(&app, &c, v, "2026-12-01", 3_000_000, 0, 0).await;
    let b = make_order(&app, &c, v, "2026-12-02", 4_000_000, 0, 0).await;
    let later = make_order(&app, &c, v, "2026-12-03", 9_000_000, 0, 0).await;
    receive(&app, &c, &b["id"], "2026-12-04").await;
    receive(&app, &c, &a["id"], "2026-12-05").await;
    let cust = customer_of(&a);

    deposit(&app, &c, cust, 5_000_000, "2026-12-10").await;
    // b was received first, so it is paid first.
    assert_eq!(order(&app, &c, &b["id"]).await["paid"], 4_000_000);
    assert_eq!(order(&app, &c, &a["id"]).await["paid"], 1_000_000);
    // Not received yet: untouched.
    assert_eq!(order(&app, &c, &later["id"]).await["paid"], 0);
    assert_eq!(summary(&app, &c, cust).await["balance"], 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn spent_deposit_cannot_be_removed_until_payment_deleted(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    let cust = customer_of(&o);
    let (_, d) = deposit(&app, &c, cust, 6_000_000, "2026-12-01").await;
    receive(&app, &c, &o["id"], "2026-12-05").await;

    let path = format!("/api/deposits/{}", d["id"]);
    let (s, e) = app.request(Method::DELETE, &path, None, Some(&c)).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        e["message"].as_str().unwrap().contains("Rp 5.000.000"),
        "{e}"
    );
    let (s, _) = app
        .request(
            Method::PATCH,
            &path,
            Some(json!({ "date": "2026-12-01", "amount": 4_000_000, "method": "transfer" })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    // Lowering to what was used is fine.
    let (s, _) = app
        .request(
            Method::PATCH,
            &path,
            Some(json!({ "date": "2026-12-01", "amount": 5_000_000, "method": "tunai" })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::OK);

    // A deposit payment can't be edited, only deleted; then the deposit can go.
    let pid = summary(&app, &c, cust).await["uses"][0]["paymentId"].clone();
    let (s, e) = app
        .request(
            Method::PATCH,
            &format!("/api/payments/{pid}"),
            Some(json!({ "date": "2026-12-05", "amount": 1_000, "method": "transfer" })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/payments/{pid}"),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = app.request(Method::DELETE, &path, None, Some(&c)).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(summary(&app, &c, cust).await["balance"], 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn deposit_method_cannot_be_chosen_by_hand(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    let (s, e) = app
        .request(
            Method::POST,
            &format!("/api/orders/{}/payments", o["id"]),
            Some(json!({ "date": "2026-12-05", "amount": 1_000, "method": "deposit" })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        e["message"],
        "Pembayaran dari deposit dicatat otomatis saat DO diterima"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn order_paid_from_deposit_keeps_its_customer(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    deposit(&app, &c, customer_of(&o), 5_000_000, "2026-12-01").await;
    receive(&app, &c, &o["id"], "2026-12-05").await;
    let (s, e) = app
        .request(
            Method::PATCH,
            &format!("/api/orders/{}", o["id"]),
            Some(json!({
                "date": "2026-12-03", "vehicleId": v, "customerName": "CV Lain",
                "items": [{ "name": "Semen", "qty": "100", "unit": "sak" }],
                "price": 5_000_000,
            })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        e["message"],
        "DO ini sudah dibayar dari deposit customer, jadi customernya tidak bisa diganti"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn deposit_validation_and_audit(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    let cust = customer_of(&o);
    let (s, _) = deposit(&app, &c, cust, 0, "2026-12-01").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = deposit(&app, &c, 999_999, 1_000, "2026-12-01").await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    deposit(&app, &c, cust, 1_000_000, "2026-12-01").await;
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_log WHERE entity = 'deposit' AND action = 'create'",
    )
    .fetch_one(&app.pool)
    .await
    .unwrap();
    assert_eq!(n, 1);
    // A customer with deposits can't be deleted.
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/customers/{cust}"),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}
