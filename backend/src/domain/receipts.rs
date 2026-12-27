use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;

use crate::{
    domain::orders::{lock_stored_status, parse_qty_allow_zero},
    error::{clean, non_negative, required, validation, AppError, AppResult},
};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptItem {
    pub do_item_id: i64,
    pub name: String,
    pub unit: String,
    pub qty_sent: String,
    pub qty_received: String,
    pub shortage: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PhotoRef {
    pub id: i64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptView {
    pub id: i64,
    pub do_id: i64,
    pub date: NaiveDate,
    pub receiver_name: String,
    pub unloading_fee: i64,
    pub delivery_note_number: Option<String>,
    pub notes: Option<String>,
    pub items: Vec<ReceiptItem>,
    pub photos: Vec<PhotoRef>,
    #[serde(flatten)]
    pub meta: crate::domain::access::Meta,
}

#[derive(sqlx::FromRow)]
struct ReceiptRow {
    id: i64,
    do_id: i64,
    date: NaiveDate,
    receiver_name: String,
    unloading_fee: i64,
    delivery_note_number: Option<String>,
    notes: Option<String>,
    #[sqlx(flatten)]
    meta: crate::domain::access::Meta,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceivedItemInput {
    pub do_item_id: i64,
    pub qty_received: Value,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptInput {
    pub date: NaiveDate,
    pub receiver_name: String,
    #[serde(default)]
    pub unloading_fee: i64,
    pub delivery_note_number: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub items: Vec<ReceivedItemInput>,
}

/// The receipt of order `do_id`, or `None`.
pub async fn find(conn: &mut PgConnection, do_id: i64) -> AppResult<Option<ReceiptView>> {
    let row: Option<ReceiptRow> = sqlx::query_as(
        "SELECT id, do_id, date, receiver_name, unloading_fee, delivery_note_number, notes, \
         created_by, created_at FROM receipts WHERE do_id = $1",
    )
    .bind(do_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(r) = row else { return Ok(None) };
    let items: Vec<ReceiptItem> = sqlx::query_as(
        "SELECT di.id AS do_item_id, di.name, di.unit, di.qty::text AS qty_sent, \
           COALESCE(ri.qty_received, di.qty)::text AS qty_received, \
           GREATEST(di.qty - COALESCE(ri.qty_received, di.qty), 0)::numeric(12,2)::text AS shortage \
         FROM do_items di LEFT JOIN receipt_items ri ON ri.do_item_id = di.id AND ri.receipt_id = $2 \
         WHERE di.do_id = $1 ORDER BY di.position, di.id",
    )
    .bind(do_id)
    .bind(r.id)
    .fetch_all(&mut *conn)
    .await?;
    let photo_ids: Vec<i64> =
        sqlx::query_scalar("SELECT id FROM receipt_photos WHERE receipt_id = $1 ORDER BY id")
            .bind(r.id)
            .fetch_all(&mut *conn)
            .await?;
    Ok(Some(ReceiptView {
        id: r.id,
        do_id: r.do_id,
        date: r.date,
        receiver_name: r.receiver_name,
        unloading_fee: r.unloading_fee,
        delivery_note_number: r.delivery_note_number,
        notes: r.notes,
        items,
        photos: photo_ids
            .into_iter()
            .map(|id| PhotoRef {
                id,
                url: format!("/api/photos/{id}"),
            })
            .collect(),
        meta: r.meta,
    }))
}

/// Creates or replaces the receipt of order `do_id`.
pub async fn put(
    conn: &mut PgConnection,
    user: i64,
    do_id: i64,
    input: ReceiptInput,
) -> AppResult<ReceiptView> {
    let receiver = required(&input.receiver_name, "Nama penerima wajib diisi")?;
    let fee = non_negative(input.unloading_fee, "Jasa bongkar")?;
    match lock_stored_status(conn, do_id).await?.as_str() {
        "batal" => {
            return Err(validation(
                "DO yang dibatalkan tidak bisa dicatat penerimaannya",
            ))
        }
        "dibuat" => {
            sqlx::query(
                "UPDATE delivery_orders SET status = 'berangkat', updated_by = $2, updated_at = now() WHERE id = $1",
            )
            .bind(do_id)
            .bind(user)
            .execute(&mut *conn)
            .await?;
        }
        _ => {}
    }
    let item_ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM do_items WHERE do_id = $1")
        .bind(do_id)
        .fetch_all(&mut *conn)
        .await?;
    let mut received = Vec::with_capacity(input.items.len());
    for i in &input.items {
        if !item_ids.contains(&i.do_item_id) {
            return Err(validation("Barang tidak ada di DO ini"));
        }
        received.push((i.do_item_id, parse_qty_allow_zero(&i.qty_received)?));
    }
    let receipt_id: i64 = sqlx::query_scalar(
        "INSERT INTO receipts (do_id, date, receiver_name, unloading_fee, delivery_note_number, notes, created_by, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7) \
         ON CONFLICT (do_id) DO UPDATE SET date = EXCLUDED.date, receiver_name = EXCLUDED.receiver_name, \
           unloading_fee = EXCLUDED.unloading_fee, delivery_note_number = EXCLUDED.delivery_note_number, \
           notes = EXCLUDED.notes, updated_by = EXCLUDED.updated_by, updated_at = now() \
         RETURNING id",
    )
    .bind(do_id)
    .bind(input.date)
    .bind(receiver)
    .bind(fee)
    .bind(clean(input.delivery_note_number))
    .bind(clean(input.notes))
    .bind(user)
    .fetch_one(&mut *conn)
    .await?;
    // Every DO item gets a row; items not sent default to the quantity on the DO.
    sqlx::query(
        "INSERT INTO receipt_items (receipt_id, do_item_id, qty_received) \
         SELECT $1, id, qty FROM do_items WHERE do_id = $2 \
         ON CONFLICT (receipt_id, do_item_id) DO NOTHING",
    )
    .bind(receipt_id)
    .bind(do_id)
    .execute(&mut *conn)
    .await?;
    for (item_id, qty) in received {
        sqlx::query(
            "UPDATE receipt_items SET qty_received = $3::numeric WHERE receipt_id = $1 AND do_item_id = $2",
        )
        .bind(receipt_id)
        .bind(item_id)
        .bind(qty)
        .execute(&mut *conn)
        .await?;
    }
    find(conn, do_id).await?.ok_or(AppError::NotFound)
}

/// Deletes the receipt of `do_id`. Returns it and the photo files to remove after commit.
pub async fn delete(conn: &mut PgConnection, do_id: i64) -> AppResult<(ReceiptView, Vec<String>)> {
    let receipt = find(conn, do_id).await?.ok_or(AppError::NotFound)?;
    let files = crate::domain::photos::files_for_order(conn, do_id).await?;
    sqlx::query("DELETE FROM receipts WHERE id = $1")
        .bind(receipt.id)
        .execute(&mut *conn)
        .await?;
    Ok((receipt, files))
}
