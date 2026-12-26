mod common;

use armada::domain::reminders::{self, tax_stage};
use axum::http::Method;
use chrono::NaiveDate;
use common::{make_order, make_vehicle, TestApp};
use serde_json::json;
use sqlx::PgPool;

fn d(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

async fn keys(app: &TestApp) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT DISTINCT dedupe_key FROM notifications WHERE dedupe_key IS NOT NULL ORDER BY 1",
    )
    .fetch_all(&app.pool)
    .await
    .unwrap()
}

#[test]
fn tax_stage_table() {
    assert_eq!(tax_stage(31), None);
    assert_eq!(tax_stage(30), Some("d30"));
    assert_eq!(tax_stage(8), Some("d30"));
    assert_eq!(tax_stage(7), Some("d7"));
    assert_eq!(tax_stage(1), Some("d7"));
    assert_eq!(tax_stage(0), Some("d0"));
    assert_eq!(tax_stage(-1), Some("overdue"));
}

async fn tax(app: &TestApp, c: &str, v: i64, due: &str, paid: Option<&str>) -> i64 {
    let (_, t) = app
        .request(
            Method::POST,
            &format!("/api/vehicles/{v}/taxes"),
            Some(json!({"kind": "kir", "dueDate": due, "paidDate": paid, "cost": 0})),
            Some(c),
        )
        .await;
    t["id"].as_i64().unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn tax_stage_catch_up_creates_only_latest(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    app.login("b@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let id = tax(&app, &c, v, "2026-12-17", None).await;
    let created = reminders::check(&app.pool, d("2026-12-15")).await.unwrap();
    assert_eq!(created.len(), 2, "one per user");
    assert_eq!(keys(&app).await, vec![format!("tax:{id}:d7")]);
    let (title, body): (String, String) =
        sqlx::query_as("SELECT title, body FROM notifications LIMIT 1")
            .fetch_one(&app.pool)
            .await
            .unwrap();
    assert_eq!(title, "Pajak KIR B 1");
    assert_eq!(body, "jatuh tempo 2 hari lagi (17 Des 2026)");
}

#[sqlx::test(migrations = "./migrations")]
async fn tax_bodies_per_stage(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    tax(&app, &c, v, "2027-01-14", None).await;
    tax(&app, &c, v, "2026-12-15", None).await;
    tax(&app, &c, v, "2026-12-10", None).await;
    reminders::check(&app.pool, d("2026-12-15")).await.unwrap();
    let bodies: Vec<String> = sqlx::query_scalar("SELECT body FROM notifications ORDER BY body")
        .fetch_all(&app.pool)
        .await
        .unwrap();
    assert_eq!(
        bodies,
        vec![
            "jatuh tempo 30 hari lagi (14 Jan 2027)",
            "jatuh tempo hari ini",
            "sudah lewat 5 hari"
        ]
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn paid_tax_no_reminder(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    tax(&app, &c, v, "2026-12-17", Some("2026-12-01")).await;
    assert!(reminders::check(&app.pool, d("2026-12-15"))
        .await
        .unwrap()
        .is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn stuck_order_after_3_days(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let old = make_order(&app, &c, v, "2026-12-11", 1000, 0, 0).await;
    let edge = make_order(&app, &c, v, "2026-12-12", 1000, 0, 0).await;
    let received = make_order(&app, &c, v, "2026-12-01", 1000, 0, 0).await;
    for o in [&old, &edge, &received] {
        app.request(
            Method::POST,
            &format!("/api/orders/{}/depart", o["id"]),
            None,
            Some(&c),
        )
        .await;
    }
    app.request(
        Method::PUT,
        &format!("/api/orders/{}/receipt", received["id"]),
        Some(json!({"date": "2026-12-03", "receiverName": "Budi"})),
        Some(&c),
    )
    .await;
    sqlx::query("DELETE FROM notifications")
        .execute(&app.pool)
        .await
        .unwrap();
    reminders::check(&app.pool, d("2026-12-15")).await.unwrap();
    assert_eq!(keys(&app).await, vec![format!("order_stuck:{}", old["id"])]);
    let (title, body): (String, String) =
        sqlx::query_as("SELECT title, body FROM notifications WHERE kind = 'order_stuck'")
            .fetch_one(&app.pool)
            .await
            .unwrap();
    assert_eq!(title, "DO-2612-001 belum diterima");
    assert_eq!(body, "Sudah 4 hari berangkat, penerimaan belum dicatat");
}

#[sqlx::test(migrations = "./migrations")]
async fn receivable_every_30_days(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    let o = make_order(&app, &c, v, "2026-11-01", 5_000_000, 0, 0).await;
    app.request(
        Method::PUT,
        &format!("/api/orders/{}/receipt", o["id"]),
        Some(json!({"date": "2026-11-15", "receiverName": "Budi"})),
        Some(&c),
    )
    .await;
    app.request(
        Method::POST,
        &format!("/api/orders/{}/payments", o["id"]),
        Some(json!({"date": "2026-11-20", "amount": 2_000_000, "method": "tunai"})),
        Some(&c),
    )
    .await;
    sqlx::query("DELETE FROM notifications")
        .execute(&app.pool)
        .await
        .unwrap();
    assert!(reminders::check(&app.pool, d("2026-12-14"))
        .await
        .unwrap()
        .is_empty());
    reminders::check(&app.pool, d("2026-12-15")).await.unwrap();
    assert_eq!(keys(&app).await, vec![format!("receivable:{}:1", o["id"])]);
    let body: String = sqlx::query_scalar("SELECT body FROM notifications")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(
        body,
        "DO-2611-001 sudah 30 hari belum lunas: sisa Rp 3.000.000"
    );
    reminders::check(&app.pool, d("2027-01-14")).await.unwrap();
    assert_eq!(keys(&app).await.len(), 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn check_is_idempotent(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    tax(&app, &c, v, "2026-12-17", None).await;
    let first = reminders::check(&app.pool, d("2026-12-15")).await.unwrap();
    let (a, b) = tokio::join!(
        reminders::check(&app.pool, d("2026-12-15")),
        reminders::check(&app.pool, d("2026-12-15"))
    );
    assert_eq!(first.len(), 1);
    assert!(a.unwrap().is_empty() && b.unwrap().is_empty());
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM notifications")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn prunes_older_than_90_days(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.login("a@x.id").await;
    sqlx::query(
        "INSERT INTO notifications (user_id, kind, title, body, url, created_at) \
         SELECT id, 'activity', 't', 'b', '/', now() - interval '91 days' FROM users",
    )
    .execute(&app.pool)
    .await
    .unwrap();
    reminders::check(&app.pool, d("2026-12-15")).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM notifications")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn old_reminder_is_not_resent_after_prune(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v = make_vehicle(&app, &c, "B 1").await;
    tax(&app, &c, v, "2026-09-01", None).await;
    assert_eq!(
        reminders::check(&app.pool, d("2026-12-15"))
            .await
            .unwrap()
            .len(),
        1
    );
    sqlx::query("UPDATE notifications SET created_at = now() - interval '91 days'")
        .execute(&app.pool)
        .await
        .unwrap();
    let again = reminders::check(&app.pool, d("2026-12-15")).await.unwrap();
    assert!(
        again.is_empty(),
        "still-overdue tax must not be notified again"
    );
}
