mod common;

use axum::http::{header, Method, StatusCode};
use common::{make_order, make_vehicle, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

async fn setup(app: &TestApp) -> (String, Value) {
    let c = app.login("a@x.id").await;
    let v = make_vehicle(app, &c, "B 1").await;
    let o = make_order(app, &c, v, "2026-12-03", 5_000_000, 2_000_000, 300_000).await;
    (c, o)
}

async fn put_receipt(app: &TestApp, c: &str, order_id: &Value, body: Value) -> (StatusCode, Value) {
    app.request(
        Method::PUT,
        &format!("/api/orders/{order_id}/receipt"),
        Some(body),
        Some(c),
    )
    .await
}

async fn get_order(app: &TestApp, c: &str, id: &Value) -> Value {
    app.request(Method::GET, &format!("/api/orders/{id}"), None, Some(c))
        .await
        .1
}

async fn upload(
    app: &TestApp,
    c: &str,
    order_id: &Value,
    ct: &str,
    bytes: Vec<u8>,
) -> (StatusCode, Value) {
    let (s, _, body) = app
        .request_raw(
            Method::POST,
            &format!("/api/orders/{order_id}/receipt/photos"),
            ct,
            bytes,
            Some(c),
        )
        .await;
    (s, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

fn basic() -> Value {
    json!({ "date": "2026-12-05", "receiverName": "Pak Budi", "unloadingFee": 250_000, "deliveryNoteNumber": "SJ-77" })
}

#[sqlx::test(migrations = "./migrations")]
async fn put_receipt_marks_diterima_and_finalizes_profit(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    app.request(
        Method::POST,
        &format!("/api/orders/{}/depart", o["id"]),
        None,
        Some(&c),
    )
    .await;
    let (s, r) = put_receipt(&app, &c, &o["id"], basic()).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["receiverName"], "Pak Budi");
    let got = get_order(&app, &c, &o["id"]).await;
    assert_eq!(got["status"], "diterima");
    assert_eq!(got["unloadingFee"], 250_000);
    assert_eq!(got["profit"], 2_450_000);
    assert_eq!(got["profitFinal"], true);
}

#[sqlx::test(migrations = "./migrations")]
async fn missing_items_default_to_sent_qty(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    put_receipt(&app, &c, &o["id"], basic()).await;
    let (s, r) = app
        .request(
            Method::GET,
            &format!("/api/orders/{}/receipt", o["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r["items"][0]["qtySent"], "100.00");
    assert_eq!(r["items"][0]["qtyReceived"], "100.00");
    assert_eq!(r["items"][0]["shortage"], "0.00");
    assert_eq!(get_order(&app, &c, &o["id"]).await["hasShortage"], false);
}

#[sqlx::test(migrations = "./migrations")]
async fn shortage_flagged(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    let v = o["vehicle"]["id"].as_i64().unwrap();
    make_order(&app, &c, v, "2026-12-04", 1000, 0, 0).await;
    let item_id = &o["items"][0]["id"];
    let mut body = basic();
    body["items"] = json!([{ "doItemId": item_id, "qtyReceived": "98" }]);
    let (s, r) = put_receipt(&app, &c, &o["id"], body).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["items"][0]["shortage"], "2.00");
    assert_eq!(get_order(&app, &c, &o["id"]).await["hasShortage"], true);
    let (_, list) = app
        .request(Method::GET, "/api/orders?shortage=true", None, Some(&c))
        .await;
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["id"], o["id"]);
}

#[sqlx::test(migrations = "./migrations")]
async fn receipt_on_dibuat_sets_berangkat(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    put_receipt(&app, &c, &o["id"], basic()).await;
    let stored: String = sqlx::query_scalar("SELECT status FROM delivery_orders WHERE id = $1")
        .bind(o["id"].as_i64())
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(stored, "berangkat");
}

#[sqlx::test(migrations = "./migrations")]
async fn receipt_on_batal_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    app.request(
        Method::POST,
        &format!("/api/orders/{}/cancel", o["id"]),
        Some(json!({"reason": "x"})),
        Some(&c),
    )
    .await;
    let (s, _) = put_receipt(&app, &c, &o["id"], basic()).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn cancel_blocked_by_receipt(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    put_receipt(&app, &c, &o["id"], basic()).await;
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
        "DO tidak bisa dibatalkan: sudah ada penerimaan"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn receiver_name_required(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    let mut body = basic();
    body["receiverName"] = json!(" ");
    let (s, _) = put_receipt(&app, &c, &o["id"], body).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_receipt_returns_to_berangkat_and_removes_files(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    put_receipt(&app, &c, &o["id"], basic()).await;
    let (s, p) = upload(&app, &c, &o["id"], "image/jpeg", vec![1, 2, 3]).await;
    assert_eq!(s, StatusCode::CREATED);
    let file: String = sqlx::query_scalar("SELECT file_name FROM receipt_photos WHERE id = $1")
        .bind(p["id"].as_i64())
        .fetch_one(&app.pool)
        .await
        .unwrap();
    let path = app.upload_dir.path().join(&file);
    assert!(path.exists());
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/orders/{}/receipt", o["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(get_order(&app, &c, &o["id"]).await["status"], "berangkat");
    assert!(!path.exists());
}

#[sqlx::test(migrations = "./migrations")]
async fn photo_upload_roundtrip(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    put_receipt(&app, &c, &o["id"], basic()).await;
    let (s, p) = upload(&app, &c, &o["id"], "image/jpeg", vec![9, 8, 7]).await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, headers, bytes) = app
        .request_raw(
            Method::GET,
            &format!("/api/photos/{}", p["id"]),
            "",
            vec![],
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(bytes, vec![9, 8, 7]);
    assert_eq!(headers[header::CONTENT_TYPE], "image/jpeg");
    let (_, r) = app
        .request(
            Method::GET,
            &format!("/api/orders/{}/receipt", o["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(r["photos"][0]["url"], format!("/api/photos/{}", p["id"]));
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/photos/{}", p["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "./migrations")]
async fn photo_without_receipt_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    let (s, _) = upload(&app, &c, &o["id"], "image/jpeg", vec![1]).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn photo_requires_login(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    put_receipt(&app, &c, &o["id"], basic()).await;
    let (_, p) = upload(&app, &c, &o["id"], "image/jpeg", vec![1]).await;
    let (s, _, _) = app
        .request_raw(
            Method::GET,
            &format!("/api/photos/{}", p["id"]),
            "",
            vec![],
            None,
        )
        .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn photo_heic_415(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    put_receipt(&app, &c, &o["id"], basic()).await;
    let (s, e) = upload(&app, &c, &o["id"], "image/heic", vec![1]).await;
    assert_eq!(s, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(e["message"], "Format foto harus JPEG, PNG, atau WebP");
}

#[sqlx::test(migrations = "./migrations")]
async fn photo_over_10mb_413(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    put_receipt(&app, &c, &o["id"], basic()).await;
    let (s, e) = upload(
        &app,
        &c,
        &o["id"],
        "image/jpeg",
        vec![0; 10 * 1024 * 1024 + 1],
    )
    .await;
    assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(e["message"], "Ukuran foto maksimal 10 MB");
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_order_removes_photo_files(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (c, o) = setup(&app).await;
    put_receipt(&app, &c, &o["id"], basic()).await;
    let (_, p) = upload(&app, &c, &o["id"], "image/png", vec![1, 2]).await;
    let file: String = sqlx::query_scalar("SELECT file_name FROM receipt_photos WHERE id = $1")
        .bind(p["id"].as_i64())
        .fetch_one(&app.pool)
        .await
        .unwrap();
    let path = app.upload_dir.path().join(&file);
    assert!(path.exists());
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/orders/{}", o["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert!(!path.exists());
}
