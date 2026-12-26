mod common;

use axum::http::{Method, StatusCode};
use common::{make_order, make_vehicle, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

fn sub(endpoint: &str) -> Value {
    json!({"endpoint": endpoint, "keys": {"p256dh": "BPk", "auth": "au"}, "userAgent": "test"})
}

#[sqlx::test(migrations = "./migrations")]
async fn key_is_null_without_vapid(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (s, v) = app.request(Method::GET, "/api/push/key", None, None).await;
    assert_eq!(s, StatusCode::OK);
    assert!(v["publicKey"].is_null());
}

#[sqlx::test(migrations = "./migrations")]
async fn key_is_set_when_configured(pool: PgPool) {
    let app = TestApp::with_config(pool, |c| {
        c.vapid_public_key = Some("BPUBLIC".into());
        c.vapid_private_key = Some("PRIVATE".into());
        c.vapid_subject = Some("mailto:admin@example.com".into());
    })
    .await;
    let (_, v) = app.request(Method::GET, "/api/push/key", None, None).await;
    assert_eq!(v["publicKey"], "BPUBLIC");
}

#[sqlx::test(migrations = "./migrations")]
async fn subscribe_and_receive(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let ca = app.login("a@x.id").await;
    let cb = app.login("b@x.id").await;
    let (s, _) = app
        .request(
            Method::POST,
            "/api/push/subscriptions",
            Some(sub("https://push.example/b1")),
            Some(&cb),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    let v = make_vehicle(&app, &ca, "B 1").await;
    make_order(&app, &ca, v, "2026-12-03", 1000, 0, 0).await;
    let sent = app.push.wait_for(1).await;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "https://push.example/b1");
    let payload: Value = serde_json::from_str(&sent[0].1).unwrap();
    assert_eq!(payload["title"], "DO baru DO-2612-001");
    assert_eq!(payload["url"], "/orders/1");
}

#[sqlx::test(migrations = "./migrations")]
async fn gone_subscription_is_removed(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let ca = app.login("a@x.id").await;
    let cb = app.login("b@x.id").await;
    for e in ["https://push.example/old", "https://push.example/new"] {
        app.request(
            Method::POST,
            "/api/push/subscriptions",
            Some(sub(e)),
            Some(&cb),
        )
        .await;
    }
    app.push.mark_gone("https://push.example/old");
    let v = make_vehicle(&app, &ca, "B 1").await;
    make_order(&app, &ca, v, "2026-12-03", 1000, 0, 0).await;
    app.push.wait_for(2).await;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    let endpoints: Vec<String> = sqlx::query_scalar("SELECT endpoint FROM push_subscriptions")
        .fetch_all(&app.pool)
        .await
        .unwrap();
    assert_eq!(endpoints, vec!["https://push.example/new"]);
    assert!(app
        .push
        .sent()
        .iter()
        .any(|(e, _)| e == "https://push.example/new"));
}

#[sqlx::test(migrations = "./migrations")]
async fn unsubscribe_removes(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let cb = app.login("b@x.id").await;
    app.request(
        Method::POST,
        "/api/push/subscriptions",
        Some(sub("https://push.example/b1")),
        Some(&cb),
    )
    .await;
    let (s, _) = app
        .request(
            Method::POST,
            "/api/push/unsubscribe",
            Some(json!({"endpoint": "https://push.example/b1"})),
            Some(&cb),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM push_subscriptions")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn subscribe_requires_login(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (s, _) = app
        .request(
            Method::POST,
            "/api/push/subscriptions",
            Some(sub("https://p/x")),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}
