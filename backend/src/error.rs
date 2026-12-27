use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    NotFound,
    Unauthorized,
    /// 401 with a specific message.
    UnauthorizedMsg(String),
    Validation(String),
    /// 403: signed in, but this user may not do this.
    Forbidden(String),
    UnsupportedMediaType(String),
    PayloadTooLarge(String),
    TooManyRequests(String),
    Internal(anyhow::Error),
}

pub type AppResult<T> = Result<T, AppError>;

pub fn validation(msg: impl Into<String>) -> AppError {
    AppError::Validation(msg.into())
}

pub const IN_USE: &str = "Data masih dipakai oleh data lain";

/// True when `e` is a unique-constraint violation.
pub fn is_unique_violation(e: &sqlx::Error) -> bool {
    matches!(e, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

/// Maps a unique violation to a 422 with `msg`, anything else as usual.
pub fn unique_as(msg: &'static str) -> impl Fn(sqlx::Error) -> AppError {
    move |e| {
        if is_unique_violation(&e) {
            AppError::Validation(msg.to_string())
        } else {
            e.into()
        }
    }
}

/// Trimmed text, or `None` when blank.
pub fn clean(s: Option<String>) -> Option<String> {
    s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// Trimmed required text, or a 422 with `msg`.
pub fn required(s: &str, msg: &str) -> AppResult<String> {
    let v = s.trim();
    if v.is_empty() {
        return Err(AppError::Validation(msg.to_string()));
    }
    Ok(v.to_string())
}

/// A non-negative rupiah amount, or a 422 naming `field`.
pub fn non_negative(v: i64, field: &str) -> AppResult<i64> {
    if v < 0 {
        return Err(AppError::Validation(format!("{field} tidak boleh negatif")));
    }
    Ok(v)
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => AppError::NotFound,
            sqlx::Error::Database(ref db) if db.code().as_deref() == Some("23503") => {
                AppError::Validation(IN_USE.to_string())
            }
            other => AppError::Internal(other.into()),
        }
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        AppError::Internal(e)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            AppError::NotFound => (
                StatusCode::NOT_FOUND,
                "not_found",
                "Data tidak ditemukan".to_string(),
            ),
            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Sesi berakhir, silakan masuk lagi".to_string(),
            ),
            AppError::UnauthorizedMsg(m) => (StatusCode::UNAUTHORIZED, "unauthorized", m),
            AppError::Validation(m) => (StatusCode::UNPROCESSABLE_ENTITY, "validation", m),
            AppError::Forbidden(m) => (StatusCode::FORBIDDEN, "forbidden", m),
            AppError::UnsupportedMediaType(m) => (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "unsupported_media_type",
                m,
            ),
            AppError::PayloadTooLarge(m) => (StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large", m),
            AppError::TooManyRequests(m) => (StatusCode::TOO_MANY_REQUESTS, "too_many_requests", m),
            AppError::Internal(e) => {
                tracing::error!(error = ?e, "internal error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Terjadi kesalahan di server".to_string(),
                )
            }
        };
        (status, Json(json!({ "error": code, "message": message }))).into_response()
    }
}
