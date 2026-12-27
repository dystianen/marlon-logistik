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

/// Adds a user with `password` straight into the database.
async fn add_user(app: &TestApp, email: &str, pw: &str) {
    let hash = armada::password::hash(pw).await.unwrap();
    sqlx::query("INSERT INTO users (email, password_hash) VALUES ($1, $2)")
        .bind(email)
        .bind(hash)
        .execute(&app.pool)
        .await
        .unwrap();
}

async fn password_login(
    app: &TestApp,
    email: &str,
    pw: &str,
) -> (StatusCode, Option<String>, Value) {
    let (status, headers, body) = app
        .request_full(
            Method::POST,
            "/api/auth/login",
            Some(json!({ "email": email, "password": pw })),
            None,
        )
        .await;
    (status, session_cookie(&headers), body)
}

#[sqlx::test(migrations = "./migrations")]
async fn password_login_ok_case_insensitive_email(pool: PgPool) {
    let app = TestApp::new(pool).await;
    add_user(&app, "a@x.id", "rahasia123").await;
    let (status, cookie, body) = password_login(&app, " A@X.id ", "rahasia123").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(cookie.is_some());
    assert_eq!(body["email"], "a@x.id");
    assert!(body.get("passwordHash").is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn wrong_password_and_unknown_email_look_the_same(pool: PgPool) {
    let app = TestApp::new(pool).await;
    add_user(&app, "a@x.id", "rahasia123").await;
    let (s1, c1, b1) = password_login(&app, "a@x.id", "salah12345").await;
    let (s2, _, b2) = password_login(&app, "z@x.id", "rahasia123").await;
    assert_eq!(s1, StatusCode::UNAUTHORIZED);
    assert!(c1.is_none());
    assert_eq!(s2, StatusCode::UNAUTHORIZED);
    assert_eq!(b1["message"], "Email atau password salah");
    assert_eq!(b1["message"], b2["message"]);
}

#[sqlx::test(migrations = "./migrations")]
async fn user_without_password_cannot_log_in(pool: PgPool) {
    let app = TestApp::new(pool).await;
    users::seed_initial(&app.pool, &["a@x.id".into()])
        .await
        .unwrap();
    let (status, _, _) = password_login(&app, "a@x.id", "").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn locked_after_five_wrong_passwords(pool: PgPool) {
    let app = TestApp::new(pool).await;
    add_user(&app, "a@x.id", "rahasia123").await;
    for _ in 0..5 {
        password_login(&app, "a@x.id", "salah12345").await;
    }
    let (status, _, body) = password_login(&app, "a@x.id", "rahasia123").await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        body["message"],
        "Terlalu banyak percobaan masuk. Coba lagi dalam 15 menit."
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn initial_password_only_fills_missing(pool: PgPool) {
    let app = TestApp::new(pool).await;
    users::seed_initial(&app.pool, &["a@x.id".into()])
        .await
        .unwrap();
    add_user(&app, "b@x.id", "punyaB1234").await;
    let n = users::set_missing_passwords(&app.pool, "awal12345")
        .await
        .unwrap();
    assert_eq!(n, 1);
    assert_eq!(
        password_login(&app, "a@x.id", "awal12345").await.0,
        StatusCode::OK
    );
    assert_eq!(
        password_login(&app, "b@x.id", "punyaB1234").await.0,
        StatusCode::OK
    );
    assert_eq!(
        users::set_missing_passwords(&app.pool, "x").await.unwrap(),
        0
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn set_password_signs_user_out_elsewhere_and_is_audited(pool: PgPool) {
    let app = TestApp::new(pool).await;
    add_user(&app, "b@x.id", "lamaB12345").await;
    let (_, b_cookie, b) = password_login(&app, "b@x.id", "lamaB12345").await;
    let b_cookie = b_cookie.unwrap();
    let a_cookie = app.login("a@x.id").await;

    let (status, body) = app
        .request(
            Method::PUT,
            &format!("/api/users/{}/password", b["id"]),
            Some(json!({"password": "pendek"})),
            Some(&a_cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Password minimal 8 karakter");

    let (status, _) = app
        .request(
            Method::PUT,
            &format!("/api/users/{}/password", b["id"]),
            Some(json!({"password": "baruB12345"})),
            Some(&a_cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    // B's old session is gone, A's stays.
    let (s, _) = app
        .request(Method::GET, "/api/me", None, Some(&b_cookie))
        .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, _) = app
        .request(Method::GET, "/api/me", None, Some(&a_cookie))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        password_login(&app, "b@x.id", "lamaB12345").await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        password_login(&app, "b@x.id", "baruB12345").await.0,
        StatusCode::OK
    );

    let after: Value = sqlx::query_scalar(
        "SELECT after FROM audit_log WHERE entity = 'user' ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&app.pool)
    .await
    .unwrap();
    assert_eq!(after["passwordChanged"], true);
    assert!(!after.to_string().contains("argon2"));
}

#[sqlx::test(migrations = "./migrations")]
async fn changing_own_password_keeps_current_session(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let cookie = app.login("a@x.id").await;
    let (_, me) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    let (status, _) = app
        .request(
            Method::PUT,
            &format!("/api/users/{}/password", me["id"]),
            Some(json!({"password": "baruA12345"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (s, _) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::OK);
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
            Some(json!({"email": "b@x.id", "password": "rahasia123"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        password_login(&app, "b@x.id", "rahasia123").await.0,
        StatusCode::OK
    );
    let (status, body) = app
        .request(
            Method::POST,
            "/api/users",
            Some(json!({"email": "c@x.id", "password": "pendek"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["message"], "Password minimal 8 karakter");
    let (_, list) = app
        .request(Method::GET, "/api/users", None, Some(&cookie))
        .await;
    assert_eq!(list.as_array().unwrap().len(), 2);
    let (status, body) = app
        .request(
            Method::POST,
            "/api/users",
            Some(json!({"email": "B@x.id", "password": "rahasia123"})),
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
            Some(json!({"email": "b@x.id", "password": "rahasia123"})),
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
        Some(json!({"email": "b@x.id", "password": "rahasia123"})),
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
    assert!(body.get("googleClientId").is_none());
}
