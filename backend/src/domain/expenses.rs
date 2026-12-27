use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};

use crate::error::{clean, required, unique_as, validation, AppError, AppResult};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Category {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct CategoryInput {
    pub name: String,
}

const DUP: &str = "Nama kategori sudah ada";

pub async fn categories(pool: &PgPool) -> AppResult<Vec<Category>> {
    Ok(
        sqlx::query_as("SELECT id, name FROM expense_categories ORDER BY id")
            .fetch_all(pool)
            .await?,
    )
}

pub async fn get_category(conn: &mut PgConnection, id: i64) -> AppResult<Category> {
    Ok(
        sqlx::query_as("SELECT id, name FROM expense_categories WHERE id = $1")
            .bind(id)
            .fetch_one(conn)
            .await?,
    )
}

pub async fn create_category(conn: &mut PgConnection, input: CategoryInput) -> AppResult<Category> {
    sqlx::query_as("INSERT INTO expense_categories (name) VALUES ($1) RETURNING id, name")
        .bind(required(&input.name, "Nama kategori wajib diisi")?)
        .fetch_one(conn)
        .await
        .map_err(unique_as(DUP))
}

pub async fn rename_category(
    conn: &mut PgConnection,
    id: i64,
    input: CategoryInput,
) -> AppResult<Category> {
    sqlx::query_as("UPDATE expense_categories SET name = $2 WHERE id = $1 RETURNING id, name")
        .bind(id)
        .bind(required(&input.name, "Nama kategori wajib diisi")?)
        .fetch_optional(conn)
        .await
        .map_err(unique_as(DUP))?
        .ok_or(AppError::NotFound)
}

pub async fn delete_category(conn: &mut PgConnection, id: i64) -> AppResult<Category> {
    sqlx::query_as("DELETE FROM expense_categories WHERE id = $1 RETURNING id, name")
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(AppError::NotFound)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ref {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleRef {
    pub id: i64,
    pub plate: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Expense {
    pub id: i64,
    pub date: NaiveDate,
    pub category: Ref,
    pub amount: i64,
    pub description: Option<String>,
    pub vehicle: Option<VehicleRef>,
    #[serde(flatten)]
    pub meta: crate::domain::access::Meta,
}

#[derive(sqlx::FromRow)]
struct Row {
    id: i64,
    date: NaiveDate,
    category_id: i64,
    category_name: String,
    amount: i64,
    description: Option<String>,
    vehicle_id: Option<i64>,
    plate: Option<String>,
    #[sqlx(flatten)]
    meta: crate::domain::access::Meta,
}

impl From<Row> for Expense {
    fn from(r: Row) -> Expense {
        Expense {
            id: r.id,
            date: r.date,
            category: Ref {
                id: r.category_id,
                name: r.category_name,
            },
            amount: r.amount,
            description: r.description,
            vehicle: r
                .vehicle_id
                .zip(r.plate)
                .map(|(id, plate)| VehicleRef { id, plate }),
            meta: r.meta,
        }
    }
}

const SELECT: &str = "SELECT e.id, e.date, e.category_id, c.name AS category_name, e.amount, \
     e.description, e.vehicle_id, v.plate, e.created_by, e.created_at FROM expenses e \
     JOIN expense_categories c ON c.id = e.category_id \
     LEFT JOIN vehicles v ON v.id = e.vehicle_id";

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseFilter {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub category_id: Option<i64>,
    pub vehicle_id: Option<i64>,
    /// Paging: without `limit` every row is returned.
    pub limit: Option<i64>,
    pub cursor: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseList {
    pub items: Vec<Expense>,
    /// Sum over the whole filter, not just this page.
    pub total: i64,
    pub count: i64,
    pub next_cursor: Option<String>,
}

fn push_filters(qb: &mut QueryBuilder<Postgres>, f: &ExpenseFilter) {
    if let Some(d) = f.from {
        qb.push(" AND e.date >= ").push_bind(d);
    }
    if let Some(d) = f.to {
        qb.push(" AND e.date <= ").push_bind(d);
    }
    if let Some(c) = f.category_id {
        qb.push(" AND e.category_id = ").push_bind(c);
    }
    if let Some(v) = f.vehicle_id {
        qb.push(" AND e.vehicle_id = ").push_bind(v);
    }
}

pub async fn list(pool: &PgPool, f: &ExpenseFilter) -> AppResult<ExpenseList> {
    let cursor = f
        .cursor
        .as_deref()
        .map(crate::domain::orders::parse_cursor)
        .transpose()?;
    let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(format!("{SELECT} WHERE true"));
    push_filters(&mut qb, f);
    if let Some((d, id)) = cursor {
        qb.push(" AND (e.date, e.id) < (")
            .push_bind(d)
            .push(", ")
            .push_bind(id)
            .push(")");
    }
    qb.push(" ORDER BY e.date DESC, e.id DESC");
    let limit = f.limit.map(|l| l.clamp(1, 100));
    if let Some(l) = limit {
        qb.push(" LIMIT ").push_bind(l + 1);
    }
    let mut rows: Vec<Row> = qb.build_query_as().fetch_all(pool).await?;
    let more = limit.is_some_and(|l| rows.len() as i64 > l);
    if let Some(l) = limit {
        rows.truncate(l as usize);
    }
    let next_cursor = rows
        .last()
        .filter(|_| more)
        .map(|r| crate::domain::orders::make_cursor(r.date, r.id));
    let mut sq: QueryBuilder<Postgres> = QueryBuilder::new(
        "SELECT count(*), COALESCE(SUM(e.amount), 0)::bigint FROM expenses e WHERE true",
    );
    push_filters(&mut sq, f);
    let (count, total): (i64, i64) = sq.build_query_as().fetch_one(pool).await?;
    Ok(ExpenseList {
        items: rows.into_iter().map(Expense::from).collect(),
        total,
        count,
        next_cursor,
    })
}

pub async fn get(conn: &mut PgConnection, id: i64) -> AppResult<Expense> {
    let row: Row = sqlx::query_as(&format!("{SELECT} WHERE e.id = $1"))
        .bind(id)
        .fetch_one(conn)
        .await?;
    Ok(row.into())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseInput {
    pub date: NaiveDate,
    pub category_id: i64,
    pub amount: i64,
    pub description: Option<String>,
    pub vehicle_id: Option<i64>,
}

fn check(input: &ExpenseInput) -> AppResult<()> {
    if input.amount <= 0 {
        return Err(validation("Jumlah pengeluaran harus lebih dari 0"));
    }
    Ok(())
}

/// A foreign-key error here means a missing category or vehicle, not "in use".
fn bad_ref(e: sqlx::Error) -> AppError {
    match &e {
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23503") => {
            validation("Kategori atau truk tidak ditemukan")
        }
        _ => e.into(),
    }
}

pub async fn create(conn: &mut PgConnection, user: i64, input: ExpenseInput) -> AppResult<Expense> {
    check(&input)?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO expenses (date, category_id, amount, description, vehicle_id, created_by, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $6) RETURNING id",
    )
    .bind(input.date)
    .bind(input.category_id)
    .bind(input.amount)
    .bind(clean(input.description))
    .bind(input.vehicle_id)
    .bind(user)
    .fetch_one(&mut *conn)
    .await
    .map_err(bad_ref)?;
    get(conn, id).await
}

pub async fn update(
    conn: &mut PgConnection,
    user: i64,
    id: i64,
    input: ExpenseInput,
) -> AppResult<Expense> {
    check(&input)?;
    let n = sqlx::query(
        "UPDATE expenses SET date = $2, category_id = $3, amount = $4, description = $5, \
         vehicle_id = $6, updated_by = $7, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(input.date)
    .bind(input.category_id)
    .bind(input.amount)
    .bind(clean(input.description))
    .bind(input.vehicle_id)
    .bind(user)
    .execute(&mut *conn)
    .await
    .map_err(bad_ref)?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get(conn, id).await
}

pub async fn delete(conn: &mut PgConnection, id: i64) -> AppResult<Expense> {
    let e = get(conn, id).await?;
    sqlx::query("DELETE FROM expenses WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(e)
}
