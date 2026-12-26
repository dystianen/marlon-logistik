mod common;

use std::io::Cursor;

use axum::http::{header, Method, StatusCode};
use calamine::{open_workbook_from_rs, Data, Range, Reader, Xlsx};
use common::{seed_december, TestApp};
use serde_json::Value;
use sqlx::PgPool;

async fn download(
    app: &TestApp,
    c: &str,
    query: &str,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    app.request_raw(
        Method::GET,
        &format!("/api/reports/export.xlsx?{query}"),
        "",
        vec![],
        Some(c),
    )
    .await
}

fn workbook(bytes: Vec<u8>) -> Xlsx<Cursor<Vec<u8>>> {
    open_workbook_from_rs(Cursor::new(bytes)).expect("valid xlsx")
}

fn row_of(r: &Range<Data>, col: usize, label: &str) -> usize {
    (0..r.height())
        .find(|&i| r.get((i, col)) == Some(&Data::String(label.into())))
        .unwrap_or_else(|| panic!("no row with {label:?}"))
}

#[sqlx::test(migrations = "./migrations")]
async fn export_all_has_five_named_sheets(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    seed_december(&app, &c).await;
    let (s, h, bytes) = download(&app, &c, "report=all&month=2026-12").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        h[header::CONTENT_TYPE],
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    );
    assert!(h[header::CONTENT_DISPOSITION]
        .to_str()
        .unwrap()
        .contains("Armada-semua-2026-12.xlsx"));
    let wb = workbook(bytes);
    assert_eq!(
        wb.sheet_names(),
        [
            "Laba Rugi",
            "Per Truk",
            "Daftar DO",
            "Piutang",
            "Pengeluaran"
        ]
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn single_report_has_one_sheet(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    let (s, h, bytes) = download(&app, &c, "report=vehicles&from=2026-12-01&to=2026-12-15").await;
    assert_eq!(s, StatusCode::OK);
    assert!(h[header::CONTENT_DISPOSITION]
        .to_str()
        .unwrap()
        .contains("Armada-per-truk-2026-12-01_2026-12-15.xlsx"));
    assert_eq!(workbook(bytes).sheet_names(), ["Per Truk"]);
    let (s, _, _) = download(&app, &c, "report=nope").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn excel_matches_json(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    seed_december(&app, &c).await;
    let (_, _, bytes) = download(&app, &c, "report=all&month=2026-12").await;
    let mut wb = workbook(bytes);
    let pl = wb.worksheet_range("Laba Rugi").unwrap();
    let row = row_of(&pl, 0, "Laba bersih");
    assert_eq!(pl.get((row, 1)), Some(&Data::Float(-800000.0)));
    let (_, json) = app
        .request(
            Method::GET,
            "/api/reports/vehicles?month=2026-12",
            None,
            Some(&c),
        )
        .await;
    let trucks = wb.worksheet_range("Per Truk").unwrap();
    let header = row_of(&trucks, 0, "Plat");
    let profit_col = (0..trucks.width())
        .find(|&j| trucks.get((header, j)) == Some(&Data::String("Laba".into())))
        .unwrap();
    for v in json.as_array().unwrap() {
        let r = row_of(&trucks, 0, v["plate"].as_str().unwrap());
        assert_eq!(
            trucks.get((r, profit_col)),
            Some(&Data::Float(v["profit"].as_f64().unwrap())),
            "{v}"
        );
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn money_cells_are_numbers(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    seed_december(&app, &c).await;
    let (_, _, bytes) = download(&app, &c, "report=orders&month=2026-12").await;
    let mut wb = workbook(bytes);
    let s = wb.worksheet_range("Daftar DO").unwrap();
    let header = row_of(&s, 0, "No. DO");
    let price_col = (0..s.width())
        .find(|&j| s.get((header, j)) == Some(&Data::String("Harga".into())))
        .unwrap();
    let first = header + 1;
    assert!(
        matches!(s.get((first, price_col)), Some(Data::Float(_))),
        "{:?}",
        s.get((first, price_col))
    );
    let total = row_of(&s, 0, "Total");
    let (_, orders): (_, Value) = app
        .request(
            Method::GET,
            "/api/reports/orders?month=2026-12",
            None,
            Some(&c),
        )
        .await;
    let sum: f64 = orders
        .as_array()
        .unwrap()
        .iter()
        .filter(|o| o["status"] != "batal")
        .map(|o| o["price"].as_f64().unwrap())
        .sum();
    assert_eq!(s.get((total, price_col)), Some(&Data::Float(sum)));
}

#[sqlx::test(migrations = "./migrations")]
async fn export_requires_login(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (s, _, _) = app
        .request_raw(
            Method::GET,
            "/api/reports/export.xlsx?report=all",
            "",
            vec![],
            None,
        )
        .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn export_yearly_sheets(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let c = app.login("a@x.id").await;
    seed_december(&app, &c).await;
    let (s, h, bytes) = download(&app, &c, "report=yearly&year=2026").await;
    assert_eq!(s, StatusCode::OK);
    assert!(h[header::CONTENT_DISPOSITION]
        .to_str()
        .unwrap()
        .contains("Armada-tahunan-2026.xlsx"));
    let mut wb = workbook(bytes);
    assert_eq!(wb.sheet_names(), ["Tahunan", "Per Truk Tahunan"]);
    let y = wb.worksheet_range("Tahunan").unwrap();
    let total = row_of(&y, 0, "Total");
    let header = row_of(&y, 0, "Bulan");
    let col = (0..y.width())
        .find(|&j| y.get((header, j)) == Some(&Data::String("Pendapatan".into())))
        .unwrap();
    assert_eq!(y.get((total, col)), Some(&Data::Float(18_000_000.0)));
}
