mod common;

use axum::http::{Method, StatusCode};
use chrono::NaiveDate;
use common::TestApp;
use sqlx::PgPool;

#[sqlx::test(migrations = "./migrations")]
async fn healthz_ok(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, _, body) = app
        .request_raw(Method::GET, "/healthz", "text/plain", vec![], None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, b"ok");
}

#[sqlx::test(migrations = "./migrations")]
async fn unknown_api_route_is_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, _) = app.request(Method::GET, "/api/nope", None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[test]
fn today_is_jakarta_date() {
    // 2026-12-15 18:30 UTC is already 16 Dec in Jakarta (UTC+7)
    let now = "2026-12-15T18:30:00Z".parse().unwrap();
    assert_eq!(
        armada::time::today_jakarta(now),
        NaiveDate::from_ymd_opt(2026, 12, 16).unwrap()
    );
}
