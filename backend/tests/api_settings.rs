mod common;

use std::io::Cursor;

use axum::http::{Method, StatusCode};
use calamine::{open_workbook_from_rs, Data, Reader, Xlsx};
use common::{make_vehicle, TestApp};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrations = "./migrations")]
async fn settings_default_and_update(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let (s, v) = app
        .request(Method::GET, "/api/settings", None, Some(&c))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["businessName"], "Armada");
    let (s, v) = app
        .request(
            Method::PUT,
            "/api/settings",
            Some(
                json!({"businessName": "CV Maju Angkut", "address": "Jl. Raya 1", "phone": "0812"}),
            ),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["businessName"], "CV Maju Angkut");
    let (_, v) = app
        .request(Method::GET, "/api/settings", None, Some(&c))
        .await;
    assert_eq!(v["address"], "Jl. Raya 1");
    let (s, _) = app
        .request(
            Method::PUT,
            "/api/settings",
            Some(json!({"businessName": " "})),
            Some(&c),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE entity = 'settings'")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn audit_paging_and_filter(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let v1 = make_vehicle(&app, &c, "B 1").await;
    make_vehicle(&app, &c, "B 2").await;
    make_vehicle(&app, &c, "B 3").await;
    let (s, page) = app
        .request(Method::GET, "/api/audit?limit=2", None, Some(&c))
        .await;
    assert_eq!(s, StatusCode::OK);
    let page = page.as_array().unwrap();
    assert_eq!(page.len(), 2);
    assert_eq!(page[0]["after"]["plate"], "B 3");
    assert_eq!(page[0]["user"]["email"], "a@x.id");
    assert_eq!(page[0]["entity"], "vehicle");
    assert_eq!(page[0]["action"], "create");
    let last = page[1]["id"].as_i64().unwrap();
    let (_, next) = app
        .request(
            Method::GET,
            &format!("/api/audit?limit=2&before={last}"),
            None,
            Some(&c),
        )
        .await;
    assert_eq!(next.as_array().unwrap().len(), 1);
    app.request(
        Method::PATCH,
        &format!("/api/vehicles/{v1}"),
        Some(json!({"plate": "B 9"})),
        Some(&c),
    )
    .await;
    let (_, mine) = app
        .request(
            Method::GET,
            &format!("/api/audit?entity=vehicle&entityId={v1}"),
            None,
            Some(&c),
        )
        .await;
    let mine = mine.as_array().unwrap();
    assert_eq!(mine.len(), 2);
    assert_eq!(mine[0]["action"], "update");
}

#[sqlx::test(migrations = "./migrations")]
async fn export_uses_business_name(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    app.request(
        Method::PUT,
        "/api/settings",
        Some(json!({"businessName": "CV Maju Angkut"})),
        Some(&c),
    )
    .await;
    let (_, _, bytes) = app
        .request_raw(
            Method::GET,
            "/api/reports/export.xlsx?report=profit-loss",
            "",
            vec![],
            Some(&c),
        )
        .await;
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes)).unwrap();
    let s = wb.worksheet_range("Laba Rugi").unwrap();
    assert_eq!(s.get((0, 0)), Some(&Data::String("CV Maju Angkut".into())));
}

#[sqlx::test(migrations = "./migrations")]
async fn public_config_has_business_name(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, v) = app.request(Method::GET, "/api/config", None, None).await;
    assert_eq!(v["businessName"], "Armada");
    let c = app.login("a@x.id").await;
    app.request(
        Method::PUT,
        "/api/settings",
        Some(json!({"businessName": "CV Marlon Logistik"})),
        Some(&c),
    )
    .await;
    let (_, v) = app.request(Method::GET, "/api/config", None, None).await;
    assert_eq!(v["businessName"], "CV Marlon Logistik");
}
