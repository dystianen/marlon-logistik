use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};

use crate::{
    domain::orders::lock_stored_status,
    error::{clean, validation, AppError, AppResult},
    util::format_rupiah,
};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub id: i64,
    pub do_id: i64,
    pub date: NaiveDate,
    pub amount: i64,
    pub method: String,
    pub notes: Option<String>,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub meta: crate::domain::access::Meta,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentInput {
    pub date: NaiveDate,
    pub amount: i64,
    pub method: String,
    pub notes: Option<String>,
}

const COLS: &str = "id, do_id, date, amount, method, notes, created_by, created_at";
const METHODS: [&str; 3] = ["transfer", "tunai", "lainnya"];

pub async fn for_order(conn: &mut PgConnection, do_id: i64) -> AppResult<Vec<Payment>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {COLS} FROM payments WHERE do_id = $1 ORDER BY date, id"
    ))
    .bind(do_id)
    .fetch_all(conn)
    .await?)
}

pub async fn get(conn: &mut PgConnection, id: i64) -> AppResult<Payment> {
    Ok(
        sqlx::query_as(&format!("SELECT {COLS} FROM payments WHERE id = $1"))
            .bind(id)
            .fetch_one(conn)
            .await?,
    )
}

/// Locks the order and checks that `amount` fits in what is still owed,
/// ignoring payment `except` (the one being edited).
async fn check(
    conn: &mut PgConnection,
    do_id: i64,
    input: &PaymentInput,
    except: Option<i64>,
) -> AppResult<()> {
    if input.amount <= 0 {
        return Err(validation("Jumlah pembayaran harus lebih dari 0"));
    }
    if input.method == "deposit" {
        return Err(validation(
            "Pembayaran dari deposit dicatat otomatis saat DO diterima",
        ));
    }
    if !METHODS.contains(&input.method.as_str()) {
        return Err(validation("Metode pembayaran tidak valid"));
    }
    if lock_stored_status(conn, do_id).await? == "batal" {
        return Err(validation(
            "DO yang dibatalkan tidak bisa menerima pembayaran",
        ));
    }
    let (price, paid): (i64, i64) = sqlx::query_as(
        "SELECT o.price, COALESCE((SELECT SUM(amount) FROM payments p \
           WHERE p.do_id = o.id AND p.id IS DISTINCT FROM $2), 0)::bigint \
         FROM delivery_orders o WHERE o.id = $1",
    )
    .bind(do_id)
    .bind(except)
    .fetch_one(&mut *conn)
    .await?;
    let remaining = price - paid;
    if input.amount > remaining {
        return Err(validation(format!(
            "Pembayaran melebihi sisa tagihan (sisa {})",
            format_rupiah(remaining.max(0))
        )));
    }
    Ok(())
}

pub async fn create(
    conn: &mut PgConnection,
    user: i64,
    do_id: i64,
    input: PaymentInput,
) -> AppResult<Payment> {
    check(conn, do_id, &input, None).await?;
    Ok(sqlx::query_as(&format!(
        "INSERT INTO payments (do_id, date, amount, method, notes, created_by, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $6) RETURNING {COLS}"
    ))
    .bind(do_id)
    .bind(input.date)
    .bind(input.amount)
    .bind(&input.method)
    .bind(clean(input.notes))
    .bind(user)
    .fetch_one(conn)
    .await?)
}

pub async fn update(
    conn: &mut PgConnection,
    user: i64,
    id: i64,
    input: PaymentInput,
) -> AppResult<Payment> {
    let before = get(conn, id).await?;
    if before.method == "deposit" {
        return Err(validation(
            "Pembayaran dari deposit tidak bisa diedit. Hapus saja kalau salah, saldonya kembali ke deposit customer.",
        ));
    }
    check(conn, before.do_id, &input, Some(id)).await?;
    sqlx::query_as(&format!(
        "UPDATE payments SET date = $2, amount = $3, method = $4, notes = $5, updated_by = $6, \
         updated_at = now() WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .bind(input.date)
    .bind(input.amount)
    .bind(&input.method)
    .bind(clean(input.notes))
    .bind(user)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}

pub async fn delete(conn: &mut PgConnection, id: i64) -> AppResult<Payment> {
    sqlx::query_as(&format!(
        "DELETE FROM payments WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceivableOrder {
    pub order_id: i64,
    pub number: String,
    pub receipt_date: NaiveDate,
    pub price: i64,
    pub paid: i64,
    pub outstanding: i64,
    pub age_days: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceivableCustomer {
    pub customer_id: i64,
    pub name: String,
    pub total: i64,
    pub orders: Vec<ReceivableOrder>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Receivables {
    pub total: i64,
    pub customers: Vec<ReceivableCustomer>,
}

/// Delivered (received), not cancelled orders that are not fully paid, per customer.
pub async fn receivables(pool: &PgPool, today: NaiveDate) -> AppResult<Receivables> {
    let rows: Vec<(i64, String, NaiveDate, i64, i64, i64, String)> = sqlx::query_as(
        "SELECT o.id, o.number, r.date, o.price, COALESCE(p.paid, 0)::bigint, c.id, c.name \
         FROM delivery_orders o \
         JOIN receipts r ON r.do_id = o.id \
         JOIN customers c ON c.id = o.customer_id \
         LEFT JOIN (SELECT do_id, SUM(amount) AS paid FROM payments GROUP BY do_id) p ON p.do_id = o.id \
         WHERE o.status <> 'batal' AND COALESCE(p.paid, 0) < o.price \
         ORDER BY r.date, o.id",
    )
    .fetch_all(pool)
    .await?;
    let mut customers: Vec<ReceivableCustomer> = vec![];
    for (order_id, number, receipt_date, price, paid, cid, name) in rows {
        let order = ReceivableOrder {
            order_id,
            number,
            receipt_date,
            price,
            paid,
            outstanding: price - paid,
            age_days: (today - receipt_date).num_days(),
        };
        match customers.iter_mut().find(|c| c.customer_id == cid) {
            Some(c) => {
                c.total += order.outstanding;
                c.orders.push(order);
            }
            None => customers.push(ReceivableCustomer {
                customer_id: cid,
                name,
                total: order.outstanding,
                orders: vec![order],
            }),
        }
    }
    customers.sort_by(|a, b| b.total.cmp(&a.total).then(a.name.cmp(&b.name)));
    Ok(Receivables {
        total: customers.iter().map(|c| c.total).sum(),
        customers,
    })
}
