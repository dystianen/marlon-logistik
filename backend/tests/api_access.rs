mod common;

use axum::http::{Method, StatusCode};
use common::{make_order, make_vehicle, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

/// Signs in `email` as a staf user.
async fn staf(app: &TestApp, email: &str) -> String {
    let c = app.login(email).await;
    sqlx::query("UPDATE users SET role = 'staf' WHERE email = $1")
        .bind(email)
        .execute(&app.pool)
        .await
        .unwrap();
    c
}

async fn patch(app: &TestApp, id: i64, c: &str) -> (StatusCode, Value) {
    app.request(
        Method::PATCH,
        &format!("/api/maintenances/{id}"),
        Some(json!({ "date": "2026-12-05", "description": "Oli mesin", "cost": 2 })),
        Some(c),
    )
    .await
}

async fn put(app: &TestApp, id: i64, c: &str) -> (StatusCode, Value) {
    app.request(
        Method::PUT,
        &format!("/api/orders/{id}/receipt"),
        Some(json!({ "date": "2026-12-06", "receiverName": "Budi", "unloadingFee": 0 })),
        Some(c),
    )
    .await
}

async fn age(app: &TestApp, table: &str, id: i64, hours: i32) {
    sqlx::query(&format!(
        "UPDATE {table} SET created_at = now() - make_interval(hours => $2) WHERE id = $1"
    ))
    .bind(id)
    .bind(hours)
    .execute(&app.pool)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "./migrations")]
async fn staf_edits_own_rows_for_24_hours_only(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.login("admin@x.id").await;
    let s = staf(&app, "staf@x.id").await;
    let v = make_vehicle(&app, &admin, "B 1").await;

    // Staf can input.
    let mk = |c: String| {
        let app = &app;
        async move {
            let (st, m) = app
                .request(
                    Method::POST,
                    &format!("/api/vehicles/{v}/maintenances"),
                    Some(json!({ "date": "2026-12-05", "description": "Oli", "cost": 1 })),
                    Some(&c),
                )
                .await;
            assert_eq!(st, StatusCode::CREATED, "{m}");
            m["id"].as_i64().unwrap()
        }
    };
    let own = mk(s.clone()).await;
    let admins = mk(admin.clone()).await;

    // Own and recent: allowed. Someone else's: locked.
    assert_eq!(patch(&app, own, &s).await.0, StatusCode::OK);
    let (st, err) = patch(&app, admins, &s).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert!(err["message"].as_str().unwrap().contains("24 jam"));

    // Older than 24 hours: locked for staf, still fine for admin.
    age(&app, "maintenances", own, 25).await;
    assert_eq!(patch(&app, own, &s).await.0, StatusCode::FORBIDDEN);
    let (st, _) = app
        .request(
            Method::DELETE,
            &format!("/api/maintenances/{own}"),
            None,
            Some(&s),
        )
        .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(patch(&app, own, &admin).await.0, StatusCode::OK);
    // The vehicle itself was added by the admin.
    let (st, _) = app
        .request(
            Method::PATCH,
            &format!("/api/vehicles/{v}"),
            Some(json!({ "plate": "B 2" })),
            Some(&s),
        )
        .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    // Missing rows stay 404.
    assert_eq!(patch(&app, 99_999, &s).await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn staf_moves_orders_along_but_cannot_change_old_ones(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.login("admin@x.id").await;
    let s = staf(&app, "staf@x.id").await;
    let v = make_vehicle(&app, &admin, "B 1").await;
    let o = make_order(&app, &admin, v, "2026-12-05", 1_000_000, 100_000, 0).await;
    let id = o["id"].as_i64().unwrap();
    assert!(o["createdAt"].is_string());
    assert!(o["createdBy"].is_i64());

    // Workflow steps are input: departing and recording the receipt and a payment.
    let (st, b) = app
        .request(
            Method::POST,
            &format!("/api/orders/{id}/depart"),
            Some(json!({})),
            Some(&s),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{b}");
    let (st, b) = put(&app, id, &s).await;
    assert_eq!(st, StatusCode::OK, "{b}");
    let (st, b) = app
        .request(
            Method::POST,
            &format!("/api/orders/{id}/payments"),
            Some(json!({ "date": "2026-12-07", "amount": 1000, "method": "tunai" })),
            Some(&s),
        )
        .await;
    assert_eq!(st, StatusCode::CREATED, "{b}");

    // Editing the admin's DO is not.
    let (st, _) = app
        .request(
            Method::POST,
            &format!("/api/orders/{id}/cancel"),
            Some(json!({ "reason": "x" })),
            Some(&s),
        )
        .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    // Their own receipt, once older than a day, is locked too.
    let rid: i64 = sqlx::query_scalar("SELECT id FROM receipts WHERE do_id = $1")
        .bind(id)
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(put(&app, id, &s).await.0, StatusCode::OK);
    age(&app, "receipts", rid, 30).await;
    assert_eq!(put(&app, id, &s).await.0, StatusCode::FORBIDDEN);
    assert_eq!(put(&app, id, &admin).await.0, StatusCode::OK);
}

#[sqlx::test(migrations = "./migrations")]
async fn users_and_settings_are_admin_only(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.login("admin@x.id").await;
    let s = staf(&app, "staf@x.id").await;
    let (_, me) = app
        .request(Method::GET, "/api/me", None, Some(&s))
        .await;
    let me_id = me["id"].as_i64().unwrap();

    let new_user = json!({ "email": "baru@x.id", "password": "rahasia-123" });
    let (st, _) = app
        .request(Method::POST, "/api/users", Some(new_user.clone()), Some(&s))
        .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = app
        .request(
            Method::PUT,
            "/api/settings",
            Some(json!({ "businessName": "X" })),
            Some(&s),
        )
        .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    // Own password is fine.
    let (st, b) = app
        .request(
            Method::PUT,
            &format!("/api/users/{me_id}/password"),
            Some(json!({ "password": "rahasia-baru-1" })),
            Some(&s),
        )
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT, "{b}");

    // Admin adds users (staf by default) and changes roles, but not their own.
    let (st, u) = app
        .request(Method::POST, "/api/users", Some(new_user), Some(&admin))
        .await;
    assert_eq!(st, StatusCode::CREATED, "{u}");
    assert_eq!(u["role"], "staf");
    let (st, u2) = app
        .request(
            Method::PUT,
            &format!("/api/users/{}/role", u["id"]),
            Some(json!({ "role": "admin" })),
            Some(&admin),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{u2}");
    assert_eq!(u2["role"], "admin");
    let admin_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE email = 'admin@x.id'")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    let (st, _) = app
        .request(
            Method::PUT,
            &format!("/api/users/{admin_id}/role"),
            Some(json!({ "role": "staf" })),
            Some(&admin),
        )
        .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    let (st, _) = app
        .request(
            Method::PUT,
            &format!("/api/users/{}/role", u["id"]),
            Some(json!({ "role": "bos" })),
            Some(&admin),
        )
        .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
}
