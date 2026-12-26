mod common;

use axum::http::{Method, StatusCode};
use common::{make_order, make_vehicle, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

async fn pay(app: &TestApp, c: &str, order_id: &Value, amount: i64) -> (StatusCode, Value) {
    app.request(
        Method::POST,
        &format!("/api/orders/{order_id}/payments"),
        Some(json!({ "date": "2026-12-12", "amount": amount, "method": "transfer" })),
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

#[sqlx::test(migrations = "./migrations")]
async fn partial_then_full_payment_status(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    receive(&app, &c, &o["id"], "2026-12-05").await;
    let (s, p) = pay(&app, &c, &o["id"], 2_000_000).await;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    let got = order(&app, &c, &o["id"]).await;
    assert_eq!(got["paid"], 2_000_000);
    assert_eq!(got["paymentStatus"], "sebagian");
    assert_eq!(got["status"], "diterima");
    pay(&app, &c, &o["id"], 3_000_000).await;
    let got = order(&app, &c, &o["id"]).await;
    assert_eq!(got["paymentStatus"], "lunas");
    assert_eq!(got["status"], "lunas");
    let (_, list) = app
        .request(
            Method::GET,
            &format!("/api/orders/{}/payments", o["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(list.as_array().unwrap().len(), 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn overpayment_rejected_with_remaining(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    pay(&app, &c, &o["id"], 4_000_000).await;
    let (s, e) = pay(&app, &c, &o["id"], 1_500_000).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        e["message"],
        "Pembayaran melebihi sisa tagihan (sisa Rp 1.000.000)"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn editing_payment_also_guards_overpayment(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    pay(&app, &c, &o["id"], 4_000_000).await;
    let (_, p2) = pay(&app, &c, &o["id"], 1_000_000).await;
    let (s, e) = app
        .request(
            Method::PATCH,
            &format!("/api/payments/{}", p2["id"]),
            Some(json!({ "date": "2026-12-12", "amount": 1_000_001, "method": "tunai" })),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        e["message"],
        "Pembayaran melebihi sisa tagihan (sisa Rp 1.000.000)"
    );
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/payments/{}", p2["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(order(&app, &c, &o["id"]).await["paid"], 4_000_000);
}

#[sqlx::test(migrations = "./migrations")]
async fn price_below_paid_rejected(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    pay(&app, &c, &o["id"], 3_000_000).await;
    let body = json!({
        "date": "2026-12-03", "vehicleId": v, "customerId": o["customer"]["id"],
        "items": [{ "name": "Semen", "qty": "100", "unit": "sak" }],
        "price": 2_000_000,
    });
    let (s, e) = app
        .request(
            Method::PATCH,
            &format!("/api/orders/{}", o["id"]),
            Some(body),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        e["message"],
        "Harga tidak boleh lebih kecil dari yang sudah dibayar (Rp 3.000.000)"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn receivables_only_received_unpaid(pool: PgPool) {
    let app = TestApp::new(pool).await; // today 2026-12-15
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let a = make_order(&app, &c, v, "2026-12-01", 5_000_000, 0, 0).await;
    let b = make_order(&app, &c, v, "2026-12-02", 2_000_000, 0, 0).await;
    let n = make_order(&app, &c, v, "2026-12-03", 3_000_000, 0, 0).await;
    receive(&app, &c, &a["id"], "2026-12-10").await;
    receive(&app, &c, &b["id"], "2026-12-10").await;
    pay(&app, &c, &a["id"], 1_500_000).await;
    pay(&app, &c, &b["id"], 2_000_000).await;
    pay(&app, &c, &n["id"], 1_000_000).await;
    let (s, r) = app
        .request(Method::GET, "/api/receivables", None, Some(&c))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r["total"], 3_500_000);
    let customers = r["customers"].as_array().unwrap();
    assert_eq!(customers.len(), 1);
    assert_eq!(customers[0]["name"], "PT Maju Jaya");
    assert_eq!(customers[0]["total"], 3_500_000);
    let orders = customers[0]["orders"].as_array().unwrap();
    assert_eq!(orders.len(), 1);
    assert_eq!(orders[0]["orderId"], a["id"]);
    assert_eq!(orders[0]["outstanding"], 3_500_000);
    assert_eq!(orders[0]["ageDays"], 5);
    assert_eq!(orders[0]["receiptDate"], "2026-12-10");
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_on_batal_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    app.request(
        Method::POST,
        &format!("/api/orders/{}/cancel", o["id"]),
        Some(json!({"reason": "x"})),
        Some(&c),
    )
    .await;
    let (s, _) = pay(&app, &c, &o["id"], 1).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn cancel_blocked_by_payment(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    pay(&app, &c, &o["id"], 1).await;
    let (s, e) = app
        .request(
            Method::POST,
            &format!("/api/orders/{}/cancel", o["id"]),
            Some(json!({"reason": "x"})),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        e["message"],
        "DO tidak bisa dibatalkan: sudah ada pembayaran"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn amount_must_be_positive(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    let (s, _) = pay(&app, &c, &o["id"], 0).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn price_edit_waits_for_concurrent_payment(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-12-03", 5_000_000, 0, 0).await;
    let id = o["id"].as_i64().unwrap();
    // A payment is being saved in another transaction: it holds the DO row lock.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM delivery_orders WHERE id = $1 FOR UPDATE")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("INSERT INTO payments (do_id, date, amount, method) VALUES ($1, '2026-12-10', 3000000, 'transfer')")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    let body = json!({
        "date": "2026-12-03", "vehicleId": v, "customerId": o["customer"]["id"],
        "items": [{ "name": "Semen", "qty": "100", "unit": "sak" }],
        "price": 2_000_000,
    });
    let path = format!("/api/orders/{id}");
    let edit = app.request(Method::PATCH, &path, Some(body), Some(&c));
    let commit = async {
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        tx.commit().await.unwrap();
    };
    let ((s, e), ()) = tokio::join!(edit, commit);
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{e}");
    assert_eq!(
        e["message"],
        "Harga tidak boleh lebih kecil dari yang sudah dibayar (Rp 3.000.000)"
    );
}
