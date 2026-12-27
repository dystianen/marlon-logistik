use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{PgConnection, Postgres, QueryBuilder};

use crate::{
    domain::customers::{self, Customer},
    error::{clean, is_unique_violation, non_negative, required, validation, AppError, AppResult},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DoStatus {
    Dibuat,
    Berangkat,
    Diterima,
    Lunas,
    Batal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PaymentStatus {
    Belum,
    Sebagian,
    Lunas,
}

/// The status shown to users. Only `dibuat | berangkat | batal` are stored;
/// `diterima` and `lunas` follow from the receipt and payments.
pub fn derive_status(stored: &str, has_receipt: bool, paid: i64, price: i64) -> DoStatus {
    match stored {
        "batal" => DoStatus::Batal,
        _ if has_receipt => {
            if paid >= price {
                DoStatus::Lunas
            } else {
                DoStatus::Diterima
            }
        }
        "berangkat" => DoStatus::Berangkat,
        _ => DoStatus::Dibuat,
    }
}

pub fn payment_status(paid: i64, price: i64) -> PaymentStatus {
    if paid >= price {
        PaymentStatus::Lunas
    } else if paid == 0 {
        PaymentStatus::Belum
    } else {
        PaymentStatus::Sebagian
    }
}

/// The same rule as [`derive_status`], in SQL over the `ov` subquery columns.
const STATUS_SQL: &str = "CASE WHEN ov.stored_status = 'batal' THEN 'batal' \
     WHEN ov.has_receipt THEN CASE WHEN ov.paid >= ov.price THEN 'lunas' ELSE 'diterima' END \
     ELSE ov.stored_status END";

/// Per-order figures that come from receipts and payments.
const SUMMARY_COLS: &str = "COALESCE(r.unloading_fee, 0) AS unloading_fee, \
     (r.id IS NOT NULL) AS has_receipt, COALESCE(pay.paid, 0)::bigint AS paid, \
     COALESCE(EXISTS (SELECT 1 FROM receipt_items ri JOIN do_items di ON di.id = ri.do_item_id \
       WHERE ri.receipt_id = r.id AND ri.qty_received < di.qty), false) AS has_shortage";
const SUMMARY_JOINS: &str = "LEFT JOIN receipts r ON r.do_id = o.id \
     LEFT JOIN (SELECT do_id, SUM(amount) AS paid FROM payments GROUP BY do_id) pay ON pay.do_id = o.id";

fn base_sql() -> String {
    format!(
        "SELECT ov.*, {STATUS_SQL} AS status FROM ( \
           SELECT o.id, o.number, o.date, o.vehicle_id, v.plate, o.customer_id, \
                  c.name AS customer_name, o.origin, o.destination, o.price, o.departure_cost, \
                  o.loading_fee, o.status AS stored_status, o.cancel_reason, o.notes, o.created_at, o.created_by, \
                  {SUMMARY_COLS} \
           FROM delivery_orders o \
           JOIN vehicles v ON v.id = o.vehicle_id \
           JOIN customers c ON c.id = o.customer_id \
           {SUMMARY_JOINS} \
         ) ov"
    )
}

#[derive(sqlx::FromRow)]
struct OrderRow {
    id: i64,
    number: String,
    date: NaiveDate,
    vehicle_id: i64,
    plate: String,
    customer_id: i64,
    customer_name: String,
    origin: Option<String>,
    destination: Option<String>,
    price: i64,
    departure_cost: i64,
    loading_fee: i64,
    stored_status: String,
    cancel_reason: Option<String>,
    notes: Option<String>,
    unloading_fee: i64,
    has_receipt: bool,
    paid: i64,
    has_shortage: bool,
    #[sqlx(flatten)]
    meta: crate::domain::access::Meta,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleRef {
    pub id: i64,
    pub plate: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerRef {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct OrderItem {
    pub id: i64,
    #[serde(skip)]
    pub do_id: i64,
    pub name: String,
    /// Decimal as text, two places (`"12.50"`).
    pub qty: String,
    pub unit: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderView {
    pub id: i64,
    pub number: String,
    pub date: NaiveDate,
    pub vehicle: VehicleRef,
    pub customer: CustomerRef,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub items: Vec<OrderItem>,
    pub price: i64,
    pub departure_cost: i64,
    pub loading_fee: i64,
    pub unloading_fee: i64,
    pub profit: i64,
    pub profit_final: bool,
    pub paid: i64,
    pub payment_status: PaymentStatus,
    pub status: DoStatus,
    pub cancel_reason: Option<String>,
    pub notes: Option<String>,
    pub has_shortage: bool,
    #[serde(flatten)]
    pub meta: crate::domain::access::Meta,
}

impl OrderView {
    fn from_row(r: OrderRow, items: Vec<OrderItem>) -> OrderView {
        let status = derive_status(&r.stored_status, r.has_receipt, r.paid, r.price);
        let profit = if status == DoStatus::Batal {
            -(r.departure_cost + r.loading_fee)
        } else {
            r.price - r.departure_cost - r.loading_fee - r.unloading_fee
        };
        OrderView {
            id: r.id,
            number: r.number,
            date: r.date,
            vehicle: VehicleRef {
                id: r.vehicle_id,
                plate: r.plate,
            },
            customer: CustomerRef {
                id: r.customer_id,
                name: r.customer_name,
            },
            origin: r.origin,
            destination: r.destination,
            items,
            price: r.price,
            departure_cost: r.departure_cost,
            loading_fee: r.loading_fee,
            unloading_fee: r.unloading_fee,
            profit,
            profit_final: r.has_receipt,
            paid: r.paid,
            payment_status: payment_status(r.paid, r.price),
            status,
            cancel_reason: r.cancel_reason,
            notes: r.notes,
            has_shortage: r.has_shortage,
            meta: r.meta,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderFilter {
    pub status: Option<DoStatus>,
    pub vehicle_id: Option<i64>,
    pub customer_id: Option<i64>,
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub q: Option<String>,
    pub shortage: Option<bool>,
    /// Paging (only used by [`page`]).
    pub limit: Option<i64>,
    pub cursor: Option<String>,
}

async fn items_for(conn: &mut PgConnection, ids: &[i64]) -> AppResult<Vec<OrderItem>> {
    Ok(sqlx::query_as(
        "SELECT id, do_id, name, qty::text AS qty, unit FROM do_items \
         WHERE do_id = ANY($1) ORDER BY do_id, position, id",
    )
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

async fn attach_items(conn: &mut PgConnection, rows: Vec<OrderRow>) -> AppResult<Vec<OrderView>> {
    let ids: Vec<i64> = rows.iter().map(|r| r.id).collect();
    let mut items = items_for(conn, &ids).await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut items)
                .into_iter()
                .partition(|i| i.do_id == r.id);
            items = rest;
            OrderView::from_row(r, mine)
        })
        .collect())
}

/// Appends the WHERE conditions of `f` to a query over the `x` subquery.
fn push_filters(qb: &mut QueryBuilder<Postgres>, f: &OrderFilter) {
    if let Some(s) = f.status {
        let s = serde_json::to_value(s)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string));
        qb.push(" AND x.status = ").push_bind(s);
    }
    if let Some(v) = f.vehicle_id {
        qb.push(" AND x.vehicle_id = ").push_bind(v);
    }
    if let Some(c) = f.customer_id {
        qb.push(" AND x.customer_id = ").push_bind(c);
    }
    if let Some(d) = f.from {
        qb.push(" AND x.date >= ").push_bind(d);
    }
    if let Some(d) = f.to {
        qb.push(" AND x.date <= ").push_bind(d);
    }
    if let Some(q) = f.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        let pattern = format!("%{q}%");
        qb.push(" AND (x.number ILIKE ")
            .push_bind(pattern.clone())
            .push(" OR x.customer_name ILIKE ")
            .push_bind(pattern)
            .push(")");
    }
    if f.shortage == Some(true) {
        qb.push(" AND x.has_shortage");
    }
}

pub async fn list(conn: &mut PgConnection, f: &OrderFilter) -> AppResult<Vec<OrderView>> {
    let mut qb: QueryBuilder<Postgres> =
        QueryBuilder::new(format!("SELECT * FROM ({}) x WHERE true", base_sql()));
    push_filters(&mut qb, f);
    qb.push(" ORDER BY x.date DESC, x.id DESC");
    let rows: Vec<OrderRow> = qb.build_query_as().fetch_all(&mut *conn).await?;
    attach_items(conn, rows).await
}

/// Keyset cursor `"YYYY-MM-DD_<id>"`: the last row of the previous page.
pub fn parse_cursor(s: &str) -> AppResult<(NaiveDate, i64)> {
    let bad = || validation("Cursor tidak valid");
    let (d, id) = s.split_once('_').ok_or_else(bad)?;
    Ok((
        d.parse().map_err(|_| bad())?,
        id.parse().map_err(|_| bad())?,
    ))
}

pub fn make_cursor(date: NaiveDate, id: i64) -> String {
    format!("{date}_{id}")
}

#[derive(Debug, Serialize)]
pub struct OrderSummary {
    /// Every matching DO, cancelled ones included.
    pub count: i64,
    /// Profit of the matching DOs that are not cancelled.
    pub profit: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderPage {
    pub items: Vec<OrderView>,
    pub next_cursor: Option<String>,
    pub summary: OrderSummary,
}

/// One page (newest first) plus a summary over the whole filter.
pub async fn page(
    conn: &mut PgConnection,
    f: &OrderFilter,
    limit: i64,
    cursor: Option<(NaiveDate, i64)>,
) -> AppResult<OrderPage> {
    let limit = limit.clamp(1, 100);
    let mut qb: QueryBuilder<Postgres> =
        QueryBuilder::new(format!("SELECT * FROM ({}) x WHERE true", base_sql()));
    push_filters(&mut qb, f);
    if let Some((d, id)) = cursor {
        qb.push(" AND (x.date, x.id) < (")
            .push_bind(d)
            .push(", ")
            .push_bind(id)
            .push(")");
    }
    qb.push(" ORDER BY x.date DESC, x.id DESC LIMIT ")
        .push_bind(limit + 1);
    let mut rows: Vec<OrderRow> = qb.build_query_as().fetch_all(&mut *conn).await?;
    let more = rows.len() as i64 > limit;
    rows.truncate(limit as usize);
    let next_cursor = rows
        .last()
        .filter(|_| more)
        .map(|r| make_cursor(r.date, r.id));
    let items = attach_items(conn, rows).await?;

    let mut sq: QueryBuilder<Postgres> = QueryBuilder::new(format!(
        "SELECT count(*), COALESCE(SUM(CASE WHEN x.status = 'batal' THEN 0 \
           ELSE x.price - x.departure_cost - x.loading_fee - x.unloading_fee END), 0)::bigint \
         FROM ({}) x WHERE true",
        base_sql()
    ));
    push_filters(&mut sq, f);
    let (count, profit): (i64, i64) = sq.build_query_as().fetch_one(&mut *conn).await?;
    Ok(OrderPage {
        items,
        next_cursor,
        summary: OrderSummary { count, profit },
    })
}

pub async fn get(conn: &mut PgConnection, id: i64) -> AppResult<OrderView> {
    let row: OrderRow =
        sqlx::query_as(&format!("SELECT * FROM ({}) x WHERE x.id = $1", base_sql()))
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    let mut views = attach_items(conn, vec![row]).await?;
    views.pop().ok_or(AppError::NotFound)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemInput {
    pub name: String,
    /// A string (`"12.5"`, `"2,5"`) or a JSON number.
    pub qty: Value,
    pub unit: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderInput {
    pub number: Option<String>,
    pub date: NaiveDate,
    pub vehicle_id: i64,
    pub customer_id: Option<i64>,
    pub customer_name: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub items: Vec<ItemInput>,
    pub price: i64,
    #[serde(default)]
    pub departure_cost: i64,
    #[serde(default)]
    pub loading_fee: i64,
    pub notes: Option<String>,
}

/// Validates a quantity: up to 10 integer digits, up to 2 decimals, greater than zero.
/// Accepts a decimal comma. Returns the normalized text (`"12.5"`).
pub fn parse_qty(v: &Value) -> AppResult<String> {
    parse_qty_inner(v, false)
}

/// Like [`parse_qty`] but zero is allowed (nothing received).
pub fn parse_qty_allow_zero(v: &Value) -> AppResult<String> {
    parse_qty_inner(v, true)
}

fn parse_qty_inner(v: &Value, allow_zero: bool) -> AppResult<String> {
    let raw = match v {
        Value::String(s) => s.trim().replace(',', "."),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    };
    let bad = || validation("Jumlah barang harus angka lebih dari 0 (maksimal 2 desimal)");
    let (int, frac) = raw.split_once('.').unwrap_or((&raw, ""));
    let digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
    if int.is_empty() || int.len() > 10 || !digits(int) || frac.len() > 2 || !digits(frac) {
        return Err(bad());
    }
    if raw.contains('.') && frac.is_empty() {
        return Err(bad());
    }
    if !allow_zero && raw.chars().all(|c| c == '0' || c == '.') {
        return Err(bad());
    }
    Ok(raw)
}

struct CleanItem {
    name: String,
    qty: String,
    unit: String,
}

fn clean_items(items: &[ItemInput]) -> AppResult<Vec<CleanItem>> {
    if items.is_empty() {
        return Err(validation("DO harus punya minimal 1 barang"));
    }
    items
        .iter()
        .map(|i| {
            Ok(CleanItem {
                name: required(&i.name, "Nama barang wajib diisi")?,
                qty: parse_qty(&i.qty)?,
                unit: required(&i.unit, "Satuan barang wajib diisi")?,
            })
        })
        .collect()
}

async fn insert_items(conn: &mut PgConnection, do_id: i64, items: &[CleanItem]) -> AppResult<()> {
    for (pos, i) in items.iter().enumerate() {
        sqlx::query(
            "INSERT INTO do_items (do_id, name, qty, unit, position) VALUES ($1, $2, $3::numeric, $4, $5)",
        )
        .bind(do_id)
        .bind(&i.name)
        .bind(&i.qty)
        .bind(&i.unit)
        .bind(pos as i16)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

async fn check_vehicle_active(conn: &mut PgConnection, vehicle_id: i64) -> AppResult<()> {
    let row: Option<(bool, String)> =
        sqlx::query_as("SELECT active, category FROM vehicles WHERE id = $1")
            .bind(vehicle_id)
            .fetch_optional(conn)
            .await?;
    match row {
        None => Err(validation("Truk tidak ditemukan")),
        Some((false, _)) => Err(validation("Truk tidak aktif")),
        Some((true, c)) if c == "operasional" => Err(validation(
            "Kendaraan operasional tidak bisa dipakai untuk DO",
        )),
        Some(_) => Ok(()),
    }
}

/// Resolves the customer from `customer_id` or `customer_name`.
/// Returns the id and the customer when it was newly created.
async fn resolve_customer(
    conn: &mut PgConnection,
    user: i64,
    input: &OrderInput,
) -> AppResult<(i64, Option<Customer>)> {
    if let Some(id) = input.customer_id {
        return match customers::get(conn, id).await {
            Ok(c) => Ok((c.id, None)),
            Err(AppError::NotFound) => Err(validation("Customer tidak ditemukan")),
            Err(e) => Err(e),
        };
    }
    let name = input.customer_name.as_deref().unwrap_or_default();
    let (c, created) = customers::find_or_create(conn, user, name).await?;
    let id = c.id;
    Ok((id, created.then_some(c)))
}

/// Serializes DO numbering (and manual numbers) for the rest of the transaction.
async fn lock_numbers(conn: &mut PgConnection) -> AppResult<()> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('do_number'))")
        .execute(conn)
        .await?;
    Ok(())
}

/// `DO-YYMM-NNN`, one more than the highest number already used that month.
/// Call after [`lock_numbers`] in the same transaction.
pub async fn next_number(conn: &mut PgConnection, date: NaiveDate) -> AppResult<String> {
    let prefix = format!("DO-{}-", date.format("%y%m"));
    let max: Option<i32> = sqlx::query_scalar(
        "SELECT max(substring(number FROM length($1) + 1)::int) FROM delivery_orders \
         WHERE number LIKE $1 || '%' AND substring(number FROM length($1) + 1) ~ '^[0-9]{1,6}$'",
    )
    .bind(&prefix)
    .fetch_one(conn)
    .await?;
    Ok(format!("{prefix}{:03}", max.unwrap_or(0) + 1))
}

fn number_taken(e: sqlx::Error) -> AppError {
    if is_unique_violation(&e) {
        validation("Nomor DO sudah dipakai")
    } else {
        e.into()
    }
}

pub struct Created {
    pub order: OrderView,
    pub new_customer: Option<Customer>,
}

pub async fn create(conn: &mut PgConnection, user: i64, input: OrderInput) -> AppResult<Created> {
    let items = clean_items(&input.items)?;
    let price = non_negative(input.price, "Harga")?;
    let departure = non_negative(input.departure_cost, "Modal berangkat")?;
    let loading = non_negative(input.loading_fee, "Jasa muat")?;
    check_vehicle_active(conn, input.vehicle_id).await?;
    let (customer_id, new_customer) = resolve_customer(conn, user, &input).await?;
    lock_numbers(conn).await?;
    let number = match clean(input.number.clone()) {
        Some(n) => n,
        None => next_number(conn, input.date).await?,
    };
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO delivery_orders (number, date, vehicle_id, customer_id, origin, destination, \
           price, departure_cost, loading_fee, notes, created_by, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11) RETURNING id",
    )
    .bind(&number)
    .bind(input.date)
    .bind(input.vehicle_id)
    .bind(customer_id)
    .bind(clean(input.origin))
    .bind(clean(input.destination))
    .bind(price)
    .bind(departure)
    .bind(loading)
    .bind(clean(input.notes))
    .bind(user)
    .fetch_one(&mut *conn)
    .await
    .map_err(number_taken)?;
    insert_items(conn, id, &items).await?;
    Ok(Created {
        order: get(conn, id).await?,
        new_customer,
    })
}

/// Stored status of order `id`, locking the row for the rest of the transaction.
pub async fn lock_stored_status(conn: &mut PgConnection, id: i64) -> AppResult<String> {
    Ok(
        sqlx::query_scalar("SELECT status FROM delivery_orders WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_one(conn)
            .await?,
    )
}

const CANCELLED_LOCKED: &str = "DO yang dibatalkan tidak bisa diubah";

pub async fn update(
    conn: &mut PgConnection,
    user: i64,
    id: i64,
    input: OrderInput,
) -> AppResult<Created> {
    // Lock first so `before.paid` includes payments committed while we waited.
    if lock_stored_status(conn, id).await? == "batal" {
        return Err(validation(CANCELLED_LOCKED));
    }
    let before = get(conn, id).await?;
    let items = clean_items(&input.items)?;
    let price = non_negative(input.price, "Harga")?;
    let departure = non_negative(input.departure_cost, "Modal berangkat")?;
    let loading = non_negative(input.loading_fee, "Jasa muat")?;
    if price < before.paid {
        return Err(validation(format!(
            "Harga tidak boleh lebih kecil dari yang sudah dibayar ({})",
            crate::util::format_rupiah(before.paid)
        )));
    }
    if input.vehicle_id != before.vehicle.id {
        check_vehicle_active(conn, input.vehicle_id).await?;
    }
    let (customer_id, new_customer) = resolve_customer(conn, user, &input).await?;
    if customer_id != before.customer.id {
        let from_deposit: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM payments WHERE do_id = $1 AND method = 'deposit')",
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
        if from_deposit {
            return Err(validation(
                "DO ini sudah dibayar dari deposit customer, jadi customernya tidak bisa diganti",
            ));
        }
    }
    lock_numbers(conn).await?;
    let number = clean(input.number.clone()).unwrap_or(before.number.clone());
    sqlx::query(
        "UPDATE delivery_orders SET number = $2, date = $3, vehicle_id = $4, customer_id = $5, \
           origin = $6, destination = $7, price = $8, departure_cost = $9, loading_fee = $10, \
           notes = $11, updated_by = $12, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(&number)
    .bind(input.date)
    .bind(input.vehicle_id)
    .bind(customer_id)
    .bind(clean(input.origin))
    .bind(clean(input.destination))
    .bind(price)
    .bind(departure)
    .bind(loading)
    .bind(clean(input.notes))
    .bind(user)
    .execute(&mut *conn)
    .await
    .map_err(number_taken)?;
    replace_items(conn, id, &before.items, &items).await?;
    Ok(Created {
        order: get(conn, id).await?,
        new_customer,
    })
}

/// Replaces the items of order `id`, keeping row ids where the position still exists
/// so data that points at an item (received quantities) survives an edit.
async fn replace_items(
    conn: &mut PgConnection,
    id: i64,
    old: &[OrderItem],
    new: &[CleanItem],
) -> AppResult<()> {
    for (pos, item) in new.iter().enumerate() {
        match old.get(pos) {
            Some(o) => {
                sqlx::query(
                    "UPDATE do_items SET name = $2, qty = $3::numeric, unit = $4, position = $5 WHERE id = $1",
                )
                .bind(o.id)
                .bind(&item.name)
                .bind(&item.qty)
                .bind(&item.unit)
                .bind(pos as i16)
                .execute(&mut *conn)
                .await?;
            }
            None => {
                sqlx::query(
                    "INSERT INTO do_items (do_id, name, qty, unit, position) VALUES ($1, $2, $3::numeric, $4, $5)",
                )
                .bind(id)
                .bind(&item.name)
                .bind(&item.qty)
                .bind(&item.unit)
                .bind(pos as i16)
                .execute(&mut *conn)
                .await?;
            }
        }
    }
    let stale: Vec<i64> = old.iter().skip(new.len()).map(|o| o.id).collect();
    if !stale.is_empty() {
        sqlx::query("DELETE FROM do_items WHERE id = ANY($1)")
            .bind(&stale)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

pub async fn depart(conn: &mut PgConnection, user: i64, id: i64) -> AppResult<OrderView> {
    if lock_stored_status(conn, id).await? != "dibuat" {
        return Err(validation(
            "DO hanya bisa diberangkatkan dari status Dibuat",
        ));
    }
    sqlx::query(
        "UPDATE delivery_orders SET status = 'berangkat', updated_by = $2, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(user)
    .execute(&mut *conn)
    .await?;
    get(conn, id).await
}

pub async fn cancel(
    conn: &mut PgConnection,
    user: i64,
    id: i64,
    reason: &str,
) -> AppResult<OrderView> {
    let reason = required(reason, "Alasan pembatalan wajib diisi")?;
    if lock_stored_status(conn, id).await? == "batal" {
        return Err(validation("DO sudah dibatalkan"));
    }
    let blockers = cancel_blockers(conn, id).await?;
    if !blockers.is_empty() {
        return Err(validation(format!(
            "DO tidak bisa dibatalkan: {}",
            blockers.join(" dan ")
        )));
    }
    sqlx::query(
        "UPDATE delivery_orders SET status = 'batal', cancel_reason = $2, updated_by = $3, \
         updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(reason)
    .bind(user)
    .execute(&mut *conn)
    .await?;
    get(conn, id).await
}

/// Reasons an order cannot be cancelled (receipt or payments already recorded).
async fn cancel_blockers(conn: &mut PgConnection, id: i64) -> AppResult<Vec<&'static str>> {
    let has_receipt: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM receipts WHERE do_id = $1)")
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    let has_payment: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM payments WHERE do_id = $1)")
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    let mut out = vec![];
    if has_receipt {
        out.push("sudah ada penerimaan");
    }
    if has_payment {
        out.push("sudah ada pembayaran");
    }
    Ok(out)
}

pub async fn delete(conn: &mut PgConnection, id: i64) -> AppResult<OrderView> {
    let before = get(conn, id).await?;
    sqlx::query("DELETE FROM delivery_orders WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(before)
}
