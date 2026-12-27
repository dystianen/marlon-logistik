mod common;

use axum::http::{header, Method, StatusCode};
use common::{make_vehicle, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

async fn maintenance(app: &TestApp, c: &str, vehicle: i64) -> Value {
    let (s, m) = app
        .request(
            Method::POST,
            &format!("/api/vehicles/{vehicle}/maintenances"),
            Some(json!({ "date": "2026-12-05", "description": "Ganti oli", "cost": 500_000 })),
            Some(c),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{m}");
    m
}

async fn upload(
    app: &TestApp,
    c: &str,
    id: &Value,
    ct: &str,
    bytes: Vec<u8>,
) -> (StatusCode, Value) {
    let (s, _, body) = app
        .request_raw(
            Method::POST,
            &format!("/api/maintenances/{id}/photos"),
            ct,
            bytes,
            Some(c),
        )
        .await;
    (s, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

#[sqlx::test(migrations = "./migrations")]
async fn photo_roundtrip_listed_on_vehicle_and_audited(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let m = maintenance(&app, &c, v).await;

    let (s, p) = upload(&app, &c, &m["id"], "image/jpeg", vec![4, 5, 6]).await;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    let url = format!("/api/maintenance-photos/{}", p["id"]);

    let (s, headers, bytes) = app
        .request_raw(Method::GET, &url, "", vec![], Some(&c))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(bytes, vec![4, 5, 6]);
    assert_eq!(headers[header::CONTENT_TYPE], "image/jpeg");
    // Login required: no public path.
    let (s, _, _) = app.request_raw(Method::GET, &url, "", vec![], None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    let (_, detail) = app
        .request(Method::GET, &format!("/api/vehicles/{v}"), None, Some(&c))
        .await;
    assert_eq!(detail["maintenances"][0]["photos"][0]["url"], url);

    let (s, _) = app.request(Method::DELETE, &url, None, Some(&c)).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let n: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE entity = 'maintenance_photo'")
            .fetch_one(&app.pool)
            .await
            .unwrap();
    assert_eq!(n, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn deleting_maintenance_removes_photo_files(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let m = maintenance(&app, &c, v).await;
    let (_, p) = upload(&app, &c, &m["id"], "image/png", vec![1, 2]).await;
    let file: String = sqlx::query_scalar("SELECT file_name FROM maintenance_photos WHERE id = $1")
        .bind(p["id"].as_i64().unwrap())
        .fetch_one(&app.pool)
        .await
        .unwrap();
    let path = app.upload_dir.path().join(&file);
    assert!(path.exists());
    let (s, _) = app
        .request(
            Method::DELETE,
            &format!("/api/maintenances/{}", m["id"]),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert!(!path.exists());
}

#[sqlx::test(migrations = "./migrations")]
async fn bad_uploads_rejected(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let m = maintenance(&app, &c, v).await;
    let (s, _) = upload(&app, &c, &m["id"], "application/pdf", vec![1]).await;
    assert_eq!(s, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    let (s, _) = upload(&app, &c, &json!(999_999), "image/jpeg", vec![1]).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = upload(&app, &c, &m["id"], "image/jpeg", vec![]).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}
