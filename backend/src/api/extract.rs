use axum::{
    extract::{FromRequest, FromRequestParts, Query, Request},
    http::{header, request::Parts, HeaderMap, Method},
    middleware::Next,
    response::Response,
};
use serde::de::DeserializeOwned;

use crate::error::{AppError, AppResult};

pub const SESSION_COOKIE: &str = "armada_session";

/// Value of cookie `name` from the request headers, if present.
pub fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.to_string())
}

fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .is_some_and(|essence| essence.trim().eq_ignore_ascii_case("application/json"))
}

/// POST/PUT/PATCH must carry `Content-Type: application/json`, otherwise 415.
pub async fn json_only(req: Request, next: Next) -> Result<Response, AppError> {
    let mutating = matches!(*req.method(), Method::POST | Method::PUT | Method::PATCH);
    if mutating && !is_json(req.headers()) {
        return Err(AppError::UnsupportedMediaType(
            "Permintaan harus berformat JSON".to_string(),
        ));
    }
    Ok(next.run(req).await)
}

/// JSON body extractor whose rejections use the API error format.
pub struct ApiJson<T>(pub T);

impl<T, S> FromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> AppResult<Self> {
        match axum::Json::<T>::from_request(req, state).await {
            Ok(axum::Json(v)) => Ok(ApiJson(v)),
            Err(rej) => Err(AppError::Validation(format!(
                "Data tidak valid: {}",
                rej.body_text()
            ))),
        }
    }
}

/// Query-string extractor whose rejections use the API error format (422).
pub struct ApiQuery<T>(pub T);

impl<T, S> FromRequestParts<S> for ApiQuery<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> AppResult<Self> {
        match Query::<T>::from_request_parts(parts, state).await {
            Ok(Query(v)) => Ok(ApiQuery(v)),
            Err(_) => Err(AppError::Validation("Parameter tidak valid".to_string())),
        }
    }
}

/// The signed-in user, from the session cookie. Missing or invalid → 401.
pub struct CurrentUser(pub crate::domain::users::User);

impl axum::extract::FromRequestParts<crate::state::AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &crate::state::AppState,
    ) -> AppResult<Self> {
        use crate::domain::{sessions, users};
        let token = cookie_value(&parts.headers, SESSION_COOKIE).ok_or(AppError::Unauthorized)?;
        let user_id = sessions::user_for_token(&state.pool, &token)
            .await?
            .ok_or(AppError::Unauthorized)?;
        match users::get(&state.pool, user_id).await {
            Ok(u) => Ok(CurrentUser(u)),
            Err(AppError::NotFound) => Err(AppError::Unauthorized),
            Err(e) => Err(e),
        }
    }
}
