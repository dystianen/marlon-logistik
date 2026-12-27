//! Customer deposits: money paid in advance. The balance is never stored; it is
//! the sum of deposits minus the order payments made with method `deposit`.
//!
//! Deposits are spent automatically: when an order is received, and when a
//! deposit is added while received orders are still unpaid (oldest first).
//!
//! Lock order: customer row first, then order rows. Callers that spend the
//! balance must hold the customer lock ([`lock_customer`]).

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use crate::{
    domain::{orders::lock_stored_status, payments::Payment},
    error::{clean, validation, AppError, AppResult},
    util::format_rupiah,
};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Deposit {
    pub id: i64,
    pub customer_id: i64,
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
pub struct DepositInput {
    pub date: NaiveDate,
    pub amount: i64,
    pub method: String,
    pub notes: Option<String>,
}

/// One order payment taken from the deposit.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DepositUse {
    pub payment_id: i64,
    pub do_id: i64,
    pub do_number: String,
    pub date: NaiveDate,
    pub amount: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DepositSummary {
    pub balance: i64,
    pub total_in: i64,
    pub total_used: i64,
    pub deposits: Vec<Deposit>,
    pub uses: Vec<DepositUse>,
}

const COLS: &str = "id, customer_id, date, amount, method, notes, created_by, created_at";
const METHODS: [&str; 3] = ["transfer", "tunai", "lainnya"];
pub const AUTO_NOTE: &str = "Dipotong otomatis dari deposit";

/// Locks customer `id` so its balance can't change underneath us.
pub async fn lock_customer(conn: &mut PgConnection, id: i64) -> AppResult<()> {
    sqlx::query_scalar::<_, i64>("SELECT id FROM customers WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(AppError::NotFound)
        .map(|_| ())
}

async fn totals(conn: &mut PgConnection, customer_id: i64) -> AppResult<(i64, i64)> {
    Ok(sqlx::query_as(
        "SELECT \
           (SELECT COALESCE(SUM(amount), 0) FROM customer_deposits WHERE customer_id = $1)::bigint, \
           (SELECT COALESCE(SUM(p.amount), 0) FROM payments p \
              JOIN delivery_orders o ON o.id = p.do_id \
              WHERE p.method = 'deposit' AND o.customer_id = $1)::bigint",
    )
    .bind(customer_id)
    .fetch_one(conn)
    .await?)
}

pub async fn balance(conn: &mut PgConnection, customer_id: i64) -> AppResult<i64> {
    let (total_in, used) = totals(conn, customer_id).await?;
    Ok(total_in - used)
}

pub async fn summary(conn: &mut PgConnection, customer_id: i64) -> AppResult<DepositSummary> {
    lock_free_exists(conn, customer_id).await?;
    let (total_in, total_used) = totals(conn, customer_id).await?;
    let deposits = sqlx::query_as(&format!(
        "SELECT {COLS} FROM customer_deposits WHERE customer_id = $1 ORDER BY date DESC, id DESC"
    ))
    .bind(customer_id)
    .fetch_all(&mut *conn)
    .await?;
    let uses = sqlx::query_as(
        "SELECT p.id AS payment_id, o.id AS do_id, o.number AS do_number, p.date, p.amount \
         FROM payments p JOIN delivery_orders o ON o.id = p.do_id \
         WHERE p.method = 'deposit' AND o.customer_id = $1 ORDER BY p.date DESC, p.id DESC",
    )
    .bind(customer_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(DepositSummary {
        balance: total_in - total_used,
        total_in,
        total_used,
        deposits,
        uses,
    })
}

async fn lock_free_exists(conn: &mut PgConnection, customer_id: i64) -> AppResult<()> {
    let found: Option<i64> = sqlx::query_scalar("SELECT id FROM customers WHERE id = $1")
        .bind(customer_id)
        .fetch_optional(conn)
        .await?;
    found.map(|_| ()).ok_or(AppError::NotFound)
}

pub async fn get(conn: &mut PgConnection, id: i64) -> AppResult<Deposit> {
    sqlx::query_as(&format!(
        "SELECT {COLS} FROM customer_deposits WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}

fn check(input: &DepositInput) -> AppResult<()> {
    if input.amount <= 0 {
        return Err(validation("Jumlah deposit harus lebih dari 0"));
    }
    if !METHODS.contains(&input.method.as_str()) {
        return Err(validation("Metode pembayaran tidak valid"));
    }
    Ok(())
}

/// Rejects a change that would leave less deposited than already spent.
async fn check_covers_used(
    conn: &mut PgConnection,
    customer_id: i64,
    removed: i64,
    added: i64,
) -> AppResult<()> {
    let (total_in, used) = totals(conn, customer_id).await?;
    if total_in - removed + added < used {
        return Err(validation(format!(
            "Deposit sudah terpakai {} untuk membayar DO. Hapus dulu pembayaran dari deposit di DO tersebut.",
            format_rupiah(used)
        )));
    }
    Ok(())
}

/// Adds a deposit. The caller must hold the customer lock.
pub async fn create(
    conn: &mut PgConnection,
    user: i64,
    customer_id: i64,
    input: DepositInput,
) -> AppResult<Deposit> {
    check(&input)?;
    Ok(sqlx::query_as(&format!(
        "INSERT INTO customer_deposits (customer_id, date, amount, method, notes, created_by, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $6) RETURNING {COLS}"
    ))
    .bind(customer_id)
    .bind(input.date)
    .bind(input.amount)
    .bind(&input.method)
    .bind(clean(input.notes))
    .bind(user)
    .fetch_one(conn)
    .await?)
}

/// Edits deposit `before`. The caller must hold the customer lock.
pub async fn update(
    conn: &mut PgConnection,
    user: i64,
    before: &Deposit,
    input: DepositInput,
) -> AppResult<Deposit> {
    check(&input)?;
    check_covers_used(conn, before.customer_id, before.amount, input.amount).await?;
    sqlx::query_as(&format!(
        "UPDATE customer_deposits SET date = $2, amount = $3, method = $4, notes = $5, \
           updated_by = $6, updated_at = now() WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(before.id)
    .bind(input.date)
    .bind(input.amount)
    .bind(&input.method)
    .bind(clean(input.notes))
    .bind(user)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}

/// Deletes deposit `before`. The caller must hold the customer lock.
pub async fn delete(conn: &mut PgConnection, before: &Deposit) -> AppResult<()> {
    check_covers_used(conn, before.customer_id, before.amount, 0).await?;
    sqlx::query("DELETE FROM customer_deposits WHERE id = $1")
        .bind(before.id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Pays what is still owed on received order `do_id` from its customer's
/// deposit, as far as the balance goes. Dated `date` or the receipt date,
/// whichever is later. The caller must hold the customer lock.
pub async fn apply_to_order(
    conn: &mut PgConnection,
    user: i64,
    do_id: i64,
    date: NaiveDate,
) -> AppResult<Option<Payment>> {
    if lock_stored_status(conn, do_id).await? == "batal" {
        return Ok(None);
    }
    let row: Option<(i64, i64, i64, NaiveDate)> = sqlx::query_as(
        "SELECT o.customer_id, o.price, \
           COALESCE((SELECT SUM(amount) FROM payments WHERE do_id = o.id), 0)::bigint, r.date \
         FROM delivery_orders o JOIN receipts r ON r.do_id = o.id WHERE o.id = $1",
    )
    .bind(do_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((customer_id, price, paid, received)) = row else {
        return Ok(None); // not received yet
    };
    let amount = (price - paid).min(balance(conn, customer_id).await?);
    if amount <= 0 {
        return Ok(None);
    }
    Ok(Some(
        sqlx::query_as(
            "INSERT INTO payments (do_id, date, amount, method, notes, created_by, updated_by) \
             VALUES ($1, $2, $3, 'deposit', $4, $5, $5) \
             RETURNING id, do_id, date, amount, method, notes, created_by, created_at",
        )
        .bind(do_id)
        .bind(date.max(received))
        .bind(amount)
        .bind(AUTO_NOTE)
        .bind(user)
        .fetch_one(conn)
        .await?,
    ))
}

/// Spends the customer's balance on received, unpaid orders, oldest receipt
/// first. The caller must hold the customer lock.
pub async fn apply_to_receivables(
    conn: &mut PgConnection,
    user: i64,
    customer_id: i64,
    date: NaiveDate,
) -> AppResult<Vec<Payment>> {
    let ids: Vec<i64> = sqlx::query_scalar(
        "SELECT o.id FROM delivery_orders o JOIN receipts r ON r.do_id = o.id \
         WHERE o.customer_id = $1 AND o.status <> 'batal' \
           AND o.price > COALESCE((SELECT SUM(amount) FROM payments WHERE do_id = o.id), 0) \
         ORDER BY r.date, o.id",
    )
    .bind(customer_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut made = vec![];
    for id in ids {
        if balance(conn, customer_id).await? <= 0 {
            break;
        }
        if let Some(p) = apply_to_order(conn, user, id, date).await? {
            made.push(p);
        }
    }
    Ok(made)
}
