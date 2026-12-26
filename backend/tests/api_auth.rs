mod common;

use armada::domain::users;
use axum::http::{Method, StatusCode};
use common::{session_cookie, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

#[sqlx::test(migrations = "./migrations")]
async fn seed_only_when_empty(pool: PgPool) {
    let n = users::seed_initial(&pool, &["a@x.id".into(), "b@x.id".into()])
        .await
        .unwrap();
    assert_eq!(n, 2);
    let n = users::seed_initial(&pool, &["c@x.id".into()])
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn google_login_registered_email_ok(pool: PgPool) {
    let app = TestApp::new(pool).await;
    users::seed_initial(&app.pool, &["a@x.id".into()])
        .await
        .unwrap();
    let (status, headers, body) = app
        .request_full(
            Method::POST,
            "/api/auth/google",
            Some(json!({ "credential": "sub1|A@X.id|Andi" })),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(session_cookie(&headers).is_some());
    assert_eq!(body["email"], "a@x.id");
    assert_eq!(body["name"], "Andi");
}

#[sqlx::test(migrations = "./migrations")]
async fn google_login_unknown_email_401(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, body) = app
        .request(
            Method::POST,
            "/api/auth/google",
            Some(json!({ "credential": "sub1|z@x.id|Z" })),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        body["message"],
        "Email ini belum terdaftar. Minta pemilik menambahkannya di Pengaturan."
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn me_requires_session(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, _) = app.request(Method::GET, "/api/me", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let cookie = app.login("a@x.id").await;
    let (status, body) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["email"], "a@x.id");
}

#[sqlx::test(migrations = "./migrations")]
async fn add_and_list_users(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let cookie = app.login("a@x.id").await;
    let (status, _) = app
        .request(
            Method::POST,
            "/api/users",
            Some(json!({"email": "b@x.id"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, list) = app
        .request(Method::GET, "/api/users", None, Some(&cookie))
        .await;
    assert_eq!(list.as_array().unwrap().len(), 2);
    let (status, body) = app
        .request(
            Method::POST,
            "/api/users",
            Some(json!({"email": "B@x.id"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Email sudah terdaftar");
}

#[sqlx::test(migrations = "./migrations")]
async fn cannot_delete_self(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let cookie = app.login("a@x.id").await;
    let (_, me) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    let (status, body) = app
        .request(
            Method::DELETE,
            &format!("/api/users/{}", me["id"]),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Tidak bisa menghapus akun sendiri");
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_other_user(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let cookie = app.login("a@x.id").await;
    let (_, b) = app
        .request(
            Method::POST,
            "/api/users",
            Some(json!({"email": "b@x.id"})),
            Some(&cookie),
        )
        .await;
    let (status, _) = app
        .request(
            Method::DELETE,
            &format!("/api/users/{}", b["id"]),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "./migrations")]
async fn user_create_is_audited(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let cookie = app.login("a@x.id").await;
    app.request(
        Method::POST,
        "/api/users",
        Some(json!({"email": "b@x.id"})),
        Some(&cookie),
    )
    .await;
    let row: (String, String, Value) =
        sqlx::query_as("SELECT entity, action, after FROM audit_log ORDER BY id DESC LIMIT 1")
            .fetch_one(&app.pool)
            .await
            .unwrap();
    assert_eq!(row.0, "user");
    assert_eq!(row.1, "create");
    assert_eq!(row.2["email"], "b@x.id");
}

#[sqlx::test(migrations = "./migrations")]
async fn logout_clears_session(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let cookie = app.login("a@x.id").await;
    let (status, _) = app
        .request(Method::POST, "/api/auth/logout", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn config_reports_dev_login(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, body) = app.request(Method::GET, "/api/config", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["devLogin"], true);
    assert_eq!(body["googleClientId"], "test-client");
}
