//! Photos of a maintenance record (workshop receipt, proof of service).
//! Files live in the same storage as delivery-note photos, under `maintenances/`.

use serde::Serialize;
use sqlx::PgConnection;

use crate::{
    domain::{
        photos::{remove_files, store},
        receipts::PhotoRef,
    },
    error::{AppError, AppResult},
    storage::Storage,
};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct MaintenancePhoto {
    pub id: i64,
    pub maintenance_id: i64,
    #[serde(skip)]
    pub file_name: String,
    pub content_type: String,
    pub size: i32,
}

const COLS: &str = "id, maintenance_id, file_name, content_type, size";

pub fn photo_ref(id: i64) -> PhotoRef {
    PhotoRef {
        id,
        url: format!("/api/maintenance-photos/{id}"),
    }
}

/// Stores the file and writes its row. On a DB error the file is removed again.
pub async fn save(
    conn: &mut PgConnection,
    storage: &dyn Storage,
    user: i64,
    maintenance_id: i64,
    content_type: &str,
    bytes: &[u8],
) -> AppResult<MaintenancePhoto> {
    crate::domain::photos::extension_for(content_type)?;
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM maintenances WHERE id = $1)")
            .bind(maintenance_id)
            .fetch_one(&mut *conn)
            .await?;
    if !exists {
        return Err(AppError::NotFound);
    }
    let (file_name, stored_type) = store(
        storage,
        &format!("maintenances/{maintenance_id}"),
        content_type,
        bytes,
    )
    .await?;
    let res: Result<MaintenancePhoto, sqlx::Error> = sqlx::query_as(&format!(
        "INSERT INTO maintenance_photos (maintenance_id, file_name, content_type, size, created_by) \
         VALUES ($1, $2, $3, $4, $5) RETURNING {COLS}"
    ))
    .bind(maintenance_id)
    .bind(&file_name)
    .bind(stored_type)
    .bind(bytes.len() as i32)
    .bind(user)
    .fetch_one(conn)
    .await;
    match res {
        Ok(p) => Ok(p),
        Err(e) => {
            remove_files(storage, std::slice::from_ref(&file_name)).await;
            Err(e.into())
        }
    }
}

pub async fn get(conn: &mut PgConnection, id: i64) -> AppResult<MaintenancePhoto> {
    sqlx::query_as(&format!(
        "SELECT {COLS} FROM maintenance_photos WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}

pub async fn delete(conn: &mut PgConnection, id: i64) -> AppResult<MaintenancePhoto> {
    sqlx::query_as(&format!(
        "DELETE FROM maintenance_photos WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}

/// Photo ids per maintenance, for the given maintenances, in upload order.
pub async fn ids_for(conn: &mut PgConnection, ids: &[i64]) -> AppResult<Vec<(i64, i64)>> {
    Ok(sqlx::query_as(
        "SELECT maintenance_id, id FROM maintenance_photos WHERE maintenance_id = ANY($1) ORDER BY id",
    )
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

/// Storage keys of the photos of maintenance `id` (to remove after it is deleted).
pub async fn files_for(conn: &mut PgConnection, id: i64) -> AppResult<Vec<String>> {
    Ok(
        sqlx::query_scalar("SELECT file_name FROM maintenance_photos WHERE maintenance_id = $1")
            .bind(id)
            .fetch_all(conn)
            .await?,
    )
}
