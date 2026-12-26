#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use armada::{build_app, config::Config, google::FakeGoogleVerifier, state::AppState};
use axum::{
    body::Body,
    http::{header, HeaderMap, Method, Request, StatusCode},
    Router,
};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

pub struct TestApp {
    pub router: Router,
    pub pool: PgPool,
    pub state: AppState,
    pub upload_dir: tempfile::TempDir,
    now: Arc<Mutex<DateTime<Utc>>>,
}

impl TestApp {
    pub async fn new(pool: PgPool) -> TestApp {
        let upload_dir = tempfile::tempdir().expect("temp upload dir");
        let config = Config::for_tests(upload_dir.path().to_path_buf());
        let now = Arc::new(Mutex::new(
            "2026-12-15T03:00:00Z".parse::<DateTime<Utc>>().unwrap(),
        ));
        let clock_now = now.clone();
        let state = AppState {
            pool: pool.clone(),
            config: Arc::new(config),
            google: Some(Arc::new(FakeGoogleVerifier)),
            clock: Arc::new(move || *clock_now.lock().unwrap_or_else(|e| e.into_inner())),
        };
        TestApp {
            router: build_app(state.clone()),
            pool,
            state,
            upload_dir,
            now,
        }
    }

    /// Ensures a user with `email` exists, signs in via dev-login and returns the
    /// `Cookie` header value.
    pub async fn login(&self, email: &str) -> String {
        sqlx::query("INSERT INTO users (email) VALUES ($1) ON CONFLICT DO NOTHING")
            .bind(email)
            .execute(&self.pool)
            .await
            .expect("insert user");
        let (status, headers, body) = self
            .request_full(
                Method::POST,
                "/api/auth/dev-login",
                Some(serde_json::json!({ "email": email })),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "dev-login failed: {body}");
        session_cookie(&headers).expect("session cookie")
    }

    pub fn set_now(&self, t: DateTime<Utc>) {
        *self.now.lock().unwrap_or_else(|e| e.into_inner()) = t;
    }

    /// JSON request. Mutating methods always carry `Content-Type: application/json`.
    /// Non-JSON bodies come back as `Value::String`.
    pub async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        cookie: Option<&str>,
    ) -> (StatusCode, Value) {
        let (status, _, value) = self.request_full(method, path, body, cookie).await;
        (status, value)
    }

    pub async fn request_full(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        cookie: Option<&str>,
    ) -> (StatusCode, HeaderMap, Value) {
        let bytes = body.map(|v| v.to_string().into_bytes()).unwrap_or_default();
        let (status, headers, bytes) = self
            .request_raw(method, path, "application/json", bytes, cookie)
            .await;
        let value = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
        (status, headers, value)
    }

    pub async fn request_raw(
        &self,
        method: Method,
        path: &str,
        content_type: &str,
        body: Vec<u8>,
        cookie: Option<&str>,
    ) -> (StatusCode, HeaderMap, Vec<u8>) {
        let mut builder = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, content_type);
        if let Some(c) = cookie {
            builder = builder.header(header::COOKIE, c);
        }
        let req = builder.body(Body::from(body)).expect("build request");
        let resp = self
            .router
            .clone()
            .oneshot(req)
            .await
            .expect("router is infallible");
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = resp
            .into_body()
            .collect()
            .await
            .expect("read body")
            .to_bytes()
            .to_vec();
        (status, headers, bytes)
    }
}

/// `armada_session=<token>` from a `Set-Cookie` header.
pub fn session_cookie(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find(|v| v.starts_with("armada_session="))
        .and_then(|v| v.split(';').next())
        .map(str::to_string)
}

/// Creates an active vehicle and returns its id.
pub async fn make_vehicle(app: &TestApp, cookie: &str, plate: &str) -> i64 {
    let (status, v) = app
        .request(
            Method::POST,
            "/api/vehicles",
            Some(serde_json::json!({ "plate": plate })),
            Some(cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    v["id"].as_i64().unwrap()
}

/// Creates a DO with one item (100 sak semen) and returns the order JSON.
pub async fn make_order(
    app: &TestApp,
    cookie: &str,
    vehicle_id: i64,
    date: &str,
    price: i64,
    departure: i64,
    loading: i64,
) -> Value {
    let (status, o) = app
        .request(
            Method::POST,
            "/api/orders",
            Some(serde_json::json!({
                "date": date,
                "vehicleId": vehicle_id,
                "customerName": "PT Maju Jaya",
                "origin": "Gresik",
                "destination": "Surabaya",
                "items": [{ "name": "Semen", "qty": "100", "unit": "sak" }],
                "price": price,
                "departureCost": departure,
                "loadingFee": loading,
            })),
            Some(cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{o}");
    o
}
