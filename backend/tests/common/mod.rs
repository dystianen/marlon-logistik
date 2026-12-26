#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use armada::{
    build_app, config::Config, google::FakeGoogleVerifier, push::RecordingPushSender,
    state::AppState, storage::LocalStorage,
};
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
    pub push: Arc<RecordingPushSender>,
    now: Arc<Mutex<DateTime<Utc>>>,
}

impl TestApp {
    pub async fn new(pool: PgPool) -> TestApp {
        Self::with_config(pool, |_| {}).await
    }

    /// Like `new`, with a hook to adjust the test config.
    pub async fn with_config(pool: PgPool, adjust: impl FnOnce(&mut Config)) -> TestApp {
        let upload_dir = tempfile::tempdir().expect("temp upload dir");
        let mut config = Config::for_tests(upload_dir.path().to_path_buf());
        adjust(&mut config);
        let push = Arc::new(RecordingPushSender::default());
        let now = Arc::new(Mutex::new(
            "2026-12-15T03:00:00Z".parse::<DateTime<Utc>>().unwrap(),
        ));
        let clock_now = now.clone();
        let state = AppState {
            pool: pool.clone(),
            config: Arc::new(config),
            google: Some(Arc::new(FakeGoogleVerifier)),
            push: push.clone(),
            storage: Arc::new(LocalStorage::new(upload_dir.path().to_path_buf()).unwrap()),
            clock: Arc::new(move || *clock_now.lock().unwrap_or_else(|e| e.into_inner())),
        };
        TestApp {
            router: build_app(state.clone()),
            pool,
            state,
            upload_dir,
            push,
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

pub struct December {
    pub truck_a: i64,
    pub truck_b: i64,
    pub do1: i64,
    pub do2: i64,
    pub do3: i64,
    pub do4: i64,
}

async fn ok(app: &TestApp, cookie: &str, method: Method, path: &str, body: Value) -> Value {
    let (s, v) = app.request(method, path, Some(body), Some(cookie)).await;
    assert!(s.is_success(), "{path}: {s} {v}");
    v
}

/// The reporting fixture from the plan (Task 8):
/// - Truck A: DO1 (3 Dec, 5.000.000, dep 2.000.000, load 300.000, received, unload 250.000),
///   DO2 (20 Dec, 4.000.000, dep 1.500.000, load 200.000, departed, no receipt),
///   DO4 (28 Nov, 9.000.000), maintenance 10 Dec 750.000, unpaid tax due 25 Dec
/// - Truck B: DO3 (5 Dec, cancelled, dep 500.000), tax paid 12 Dec 1.200.000,
///   expense "Lainnya" 15 Dec 100.000
/// - Expense "Gaji" 31 Dec 3.000.000 (no truck)
pub async fn seed_december(app: &TestApp, cookie: &str) -> December {
    let truck_a = make_vehicle(app, cookie, "B 1111 AA").await;
    let truck_b = make_vehicle(app, cookie, "B 2222 BB").await;
    let do1 = make_order(
        app,
        cookie,
        truck_a,
        "2026-12-03",
        5_000_000,
        2_000_000,
        300_000,
    )
    .await;
    ok(
        app,
        cookie,
        Method::PUT,
        &format!("/api/orders/{}/receipt", do1["id"]),
        serde_json::json!({"date": "2026-12-05", "receiverName": "Budi", "unloadingFee": 250_000}),
    )
    .await;
    let do2 = make_order(
        app,
        cookie,
        truck_a,
        "2026-12-20",
        4_000_000,
        1_500_000,
        200_000,
    )
    .await;
    ok(
        app,
        cookie,
        Method::POST,
        &format!("/api/orders/{}/depart", do2["id"]),
        serde_json::json!({}),
    )
    .await;
    let do3 = make_order(app, cookie, truck_b, "2026-12-05", 1_000_000, 500_000, 0).await;
    ok(
        app,
        cookie,
        Method::POST,
        &format!("/api/orders/{}/cancel", do3["id"]),
        serde_json::json!({"reason": "Customer batal"}),
    )
    .await;
    let do4 = make_order(app, cookie, truck_a, "2026-11-28", 9_000_000, 0, 0).await;
    ok(
        app,
        cookie,
        Method::POST,
        &format!("/api/vehicles/{truck_a}/maintenances"),
        serde_json::json!({"date": "2026-12-10", "description": "Ganti oli", "cost": 750_000}),
    )
    .await;
    ok(
        app,
        cookie,
        Method::POST,
        &format!("/api/vehicles/{truck_a}/taxes"),
        serde_json::json!({"kind": "stnk_tahunan", "dueDate": "2026-12-25"}),
    )
    .await;
    ok(app, cookie, Method::POST, &format!("/api/vehicles/{truck_b}/taxes"),
        serde_json::json!({"kind": "kir", "dueDate": "2026-12-12", "paidDate": "2026-12-12", "cost": 1_200_000})).await;
    let (_, cats) = app
        .request(Method::GET, "/api/expense-categories", None, Some(cookie))
        .await;
    let cat = |name: &str| {
        cats.as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == name)
            .unwrap()["id"]
            .clone()
    };
    ok(
        app,
        cookie,
        Method::POST,
        "/api/expenses",
        serde_json::json!({"date": "2026-12-31", "categoryId": cat("Gaji"), "amount": 3_000_000}),
    )
    .await;
    ok(app, cookie, Method::POST, "/api/expenses",
        serde_json::json!({"date": "2026-12-15", "categoryId": cat("Lainnya"), "amount": 100_000, "vehicleId": truck_b})).await;
    let id = |v: &Value| v["id"].as_i64().unwrap();
    December {
        truck_a,
        truck_b,
        do1: id(&do1),
        do2: id(&do2),
        do3: id(&do3),
        do4: id(&do4),
    }
}
