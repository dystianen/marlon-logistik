mod common;

use armada::domain::notifications::{self, NewNotification};
use axum::http::{Method, StatusCode};
use common::TestApp;
use serde_json::Value;
use sqlx::PgPool;

fn note(key: Option<&str>, url: &str) -> NewNotification {
    NewNotification {
        kind: "activity",
        dedupe_key: key.map(str::to_string),
        title: "Judul".into(),
        body: "Isi".into(),
        url: url.into(),
    }
}

async fn user_id(app: &TestApp, email: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
        .bind(email)
        .fetch_one(&app.pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn create_for_dedupes_per_user(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.login("a@x.id").await;
    app.login("b@x.id").await;
    let (a, b) = (user_id(&app, "a@x.id").await, user_id(&app, "b@x.id").await);
    let mut conn = app.pool.acquire().await.unwrap();
    let first = notifications::create_for(&mut conn, &[a, b], &note(Some("k"), "/"))
        .await
        .unwrap();
    assert_eq!(first.len(), 2);
    let again = notifications::create_for(&mut conn, &[a, b], &note(Some("k"), "/"))
        .await
        .unwrap();
    assert_eq!(again.len(), 0);
    let free = notifications::create_for(&mut conn, &[a], &note(None, "/"))
        .await
        .unwrap();
    let free2 = notifications::create_for(&mut conn, &[a], &note(None, "/"))
        .await
        .unwrap();
    assert_eq!((free.len(), free2.len()), (1, 1));
}

#[sqlx::test(migrations = "./migrations")]
async fn all_users_except_actor(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.login("a@x.id").await;
    app.login("b@x.id").await;
    let (a, b) = (user_id(&app, "a@x.id").await, user_id(&app, "b@x.id").await);
    let mut conn = app.pool.acquire().await.unwrap();
    assert_eq!(
        notifications::all_users_except(&mut conn, Some(a))
            .await
            .unwrap(),
        vec![b]
    );
    assert_eq!(
        notifications::all_users_except(&mut conn, None)
            .await
            .unwrap()
            .len(),
        2
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn list_is_own_and_counts_unread(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let ca = app.login("a@x.id").await;
    let cb = app.login("b@x.id").await;
    let a = user_id(&app, "a@x.id").await;
    let mut conn = app.pool.acquire().await.unwrap();
    notifications::create_for(&mut conn, &[a], &note(None, "/orders/1"))
        .await
        .unwrap();
    notifications::create_for(&mut conn, &[a], &note(None, "/orders/2"))
        .await
        .unwrap();
    let (s, list) = app
        .request(Method::GET, "/api/notifications", None, Some(&ca))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(list["unread"], 2);
    assert_eq!(list["items"].as_array().unwrap().len(), 2);
    assert_eq!(list["items"][0]["url"], "/orders/2");
    let (_, other) = app
        .request(Method::GET, "/api/notifications", None, Some(&cb))
        .await;
    assert_eq!(other["items"].as_array().unwrap().len(), 0);
    let last = list["items"][0]["id"].as_i64().unwrap();
    let (_, page) = app
        .request(
            Method::GET,
            &format!("/api/notifications?before={last}&limit=1"),
            None,
            Some(&ca),
        )
        .await;
    assert_eq!(page["items"][0]["url"], "/orders/1");
}

#[sqlx::test(migrations = "./migrations")]
async fn mark_read_and_read_all(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let ca = app.login("a@x.id").await;
    let cb = app.login("b@x.id").await;
    let a = user_id(&app, "a@x.id").await;
    let mut conn = app.pool.acquire().await.unwrap();
    let n = notifications::create_for(&mut conn, &[a], &note(None, "/"))
        .await
        .unwrap();
    notifications::create_for(&mut conn, &[a], &note(None, "/"))
        .await
        .unwrap();
    let id = n[0].id;
    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/notifications/{id}/read"),
            None,
            Some(&cb),
        )
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/notifications/{id}/read"),
            None,
            Some(&ca),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, list) = app
        .request(Method::GET, "/api/notifications", None, Some(&ca))
        .await;
    assert_eq!(list["unread"], 1);
    let (s, r) = app
        .request(Method::POST, "/api/notifications/read-all", None, Some(&ca))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r["updated"], 1);
    let (_, list) = app
        .request(Method::GET, "/api/notifications", None, Some(&ca))
        .await;
    assert_eq!(list["unread"], 0);
    assert!(list["items"][0]["readAt"].is_string());
}

#[sqlx::test(migrations = "./migrations")]
async fn notification_survives_deleted_target(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let ca = app.login("a@x.id").await;
    let a = user_id(&app, "a@x.id").await;
    let mut conn = app.pool.acquire().await.unwrap();
    let n = notifications::create_for(&mut conn, &[a], &note(None, "/orders/999"))
        .await
        .unwrap();
    let (_, list) = app
        .request(Method::GET, "/api/notifications", None, Some(&ca))
        .await;
    assert_eq!(list["items"][0]["url"], "/orders/999");
    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/notifications/{}/read", n[0].id),
            None,
            Some(&ca),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "./migrations")]
async fn requires_login(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (s, _): (StatusCode, Value) = app
        .request(Method::GET, "/api/notifications", None, None)
        .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}
