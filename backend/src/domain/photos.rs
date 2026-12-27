use serde::Serialize;
use sqlx::PgConnection;

use crate::{
    error::{validation, AppError, AppResult},
    storage::Storage,
    util::random_token,
};

pub const MAX_BYTES: usize = 10 * 1024 * 1024;
const ALLOWED: [(&str, &str); 3] = [
    ("image/jpeg", "jpg"),
    ("image/png", "png"),
    ("image/webp", "webp"),
];

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Photo {
    pub id: i64,
    pub receipt_id: i64,
    #[serde(skip)]
    pub file_name: String,
    pub content_type: String,
    pub size: i32,
}

/// File extension for an accepted content type, or 415.
pub fn extension_for(content_type: &str) -> AppResult<&'static str> {
    let essence = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    ALLOWED
        .iter()
        .find(|(ct, _)| *ct == essence)
        .map(|(_, ext)| *ext)
        .ok_or_else(|| {
            AppError::UnsupportedMediaType("Format foto harus JPEG, PNG, atau WebP".into())
        })
}

/// Validates an uploaded image and stores it under `prefix/`.
/// Returns the storage key and the content type it was stored with.
pub async fn store(
    storage: &dyn Storage,
    prefix: &str,
    content_type: &str,
    bytes: &[u8],
) -> AppResult<(String, &'static str)> {
    let ext = extension_for(content_type)?;
    if bytes.len() > MAX_BYTES {
        return Err(AppError::PayloadTooLarge(
            "Ukuran foto maksimal 10 MB".into(),
        ));
    }
    if bytes.is_empty() {
        return Err(validation("Foto kosong"));
    }
    let file_name = format!("{prefix}/{}.{ext}", random_token());
    let stored_type = ALLOWED
        .iter()
        .find(|(_, e)| *e == ext)
        .map(|(ct, _)| *ct)
        .unwrap_or("image/jpeg");
    storage
        .put(&file_name, stored_type, bytes)
        .await
        .map_err(AppError::Internal)?;
    Ok((file_name, stored_type))
}

/// Stores the file and writes its row. On a DB error the file is removed again.
pub async fn save(
    conn: &mut PgConnection,
    storage: &dyn Storage,
    user: i64,
    do_id: i64,
    content_type: &str,
    bytes: &[u8],
) -> AppResult<Photo> {
    // Cheap checks first, so a bad upload doesn't hit the database.
    extension_for(content_type)?;
    let receipt_id: i64 = sqlx::query_scalar("SELECT id FROM receipts WHERE do_id = $1")
        .bind(do_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| validation("Catat penerimaan dulu sebelum menambah foto"))?;
    let (file_name, stored_type) = store(
        storage,
        &format!("receipts/{receipt_id}"),
        content_type,
        bytes,
    )
    .await?;
    let res: Result<Photo, sqlx::Error> = sqlx::query_as(
        "INSERT INTO receipt_photos (receipt_id, file_name, content_type, size, created_by) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id, receipt_id, file_name, content_type, size",
    )
    .bind(receipt_id)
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

pub async fn get(conn: &mut PgConnection, id: i64) -> AppResult<Photo> {
    Ok(sqlx::query_as(
        "SELECT id, receipt_id, file_name, content_type, size FROM receipt_photos WHERE id = $1",
    )
    .bind(id)
    .fetch_one(conn)
    .await?)
}

pub async fn delete(conn: &mut PgConnection, id: i64) -> AppResult<Photo> {
    sqlx::query_as(
        "DELETE FROM receipt_photos WHERE id = $1 RETURNING id, receipt_id, file_name, content_type, size",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}

/// Storage keys of the photo files of order `do_id`.
pub async fn files_for_order(conn: &mut PgConnection, do_id: i64) -> AppResult<Vec<String>> {
    Ok(sqlx::query_scalar(
        "SELECT p.file_name FROM receipt_photos p JOIN receipts r ON r.id = p.receipt_id WHERE r.do_id = $1",
    )
    .bind(do_id)
    .fetch_all(conn)
    .await?)
}

/// Best-effort removal of files after their rows are gone.
pub async fn remove_files(storage: &dyn Storage, files: &[String]) {
    for f in files {
        if let Err(e) = storage.delete(f).await {
            tracing::warn!(file = %f, error = %e, "could not remove photo file");
        }
    }
}
