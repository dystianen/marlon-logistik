use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};

use crate::error::{clean, required, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct BusinessSettings {
    pub business_name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
}

pub async fn get(pool: &PgPool) -> AppResult<BusinessSettings> {
    let mut conn = pool.acquire().await?;
    get_conn(&mut conn).await
}

pub async fn get_conn(conn: &mut PgConnection) -> AppResult<BusinessSettings> {
    Ok(
        sqlx::query_as("SELECT business_name, address, phone FROM settings WHERE id = 1")
            .fetch_one(conn)
            .await?,
    )
}

pub async fn update(
    conn: &mut PgConnection,
    input: BusinessSettings,
) -> AppResult<BusinessSettings> {
    Ok(sqlx::query_as(
        "UPDATE settings SET business_name = $1, address = $2, phone = $3 WHERE id = 1 \
         RETURNING business_name, address, phone",
    )
    .bind(required(&input.business_name, "Nama usaha wajib diisi")?)
    .bind(clean(input.address))
    .bind(clean(input.phone))
    .fetch_one(conn)
    .await?)
}
