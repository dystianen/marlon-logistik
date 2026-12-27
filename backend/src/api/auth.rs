use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

use super::extract::{cookie_value, ApiJson, CurrentUser, SESSION_COOKIE};
use crate::{
    config::Config,
    domain::{sessions, users, users::User},
    error::{AppError, AppResult},
    password,
    state::AppState,
};

const SESSION_MAX_AGE_SECS: u32 = 30 * 24 * 60 * 60;
const NOT_REGISTERED: &str =
    "Email ini belum terdaftar. Minta pemilik menambahkannya di Pengaturan.";
const WRONG_LOGIN: &str = "Email atau password salah";
const LOCKED: &str = "Terlalu banyak percobaan masuk. Coba lagi dalam 15 menit.";

fn session_cookie(config: &Config, value: &str, max_age: u32) -> AppResult<HeaderValue> {
    let secure = if config.cookie_secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{SESSION_COOKIE}={value}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age}{secure}"
    ))
    .map_err(|e| AppError::Internal(e.into()))
}

async fn login_response(state: &AppState, user: &User) -> AppResult<Response> {
    let token = sessions::create(&state.pool, user.id).await?;
    let cookie = session_cookie(&state.config, &token, SESSION_MAX_AGE_SECS)?;
    Ok(([(header::SET_COOKIE, cookie)], Json(user.clone())).into_response())
}

/// Public app config. The business name is shown on the login page and as the app title.
pub async fn config(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let business = crate::domain::settings::get(&state.pool).await?;
    Ok(Json(json!({
        "devLogin": state.config.dev_login,
        "businessName": business.business_name,
    })))
}

#[derive(Deserialize)]
pub struct LoginBody {
    email: String,
    password: String,
}

pub async fn login(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<LoginBody>,
) -> AppResult<Response> {
    let email = body.email.trim().to_lowercase();
    if state.login_limit.is_locked(&email) {
        return Err(AppError::TooManyRequests(LOCKED.into()));
    }
    let found = users::find_for_login(&state.pool, &email).await?;
    let (user, stored) = match found {
        Some((u, h)) => (Some(u), h),
        None => (None, None),
    };
    // Always verify, so an unknown email takes as long as a wrong password.
    let ok = password::verify(&body.password, stored).await;
    match user {
        Some(user) if ok => {
            state.login_limit.reset(&email);
            login_response(&state, &user).await
        }
        _ => {
            state.login_limit.record_failure(&email);
            Err(AppError::UnauthorizedMsg(WRONG_LOGIN.into()))
        }
    }
}

#[derive(Deserialize)]
pub struct DevLoginBody {
    email: String,
}

/// Only routed when `DEV_LOGIN=true`.
pub async fn dev_login(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<DevLoginBody>,
) -> AppResult<Response> {
    let user = users::find_by_email(&state.pool, &body.email)
        .await?
        .ok_or_else(|| AppError::UnauthorizedMsg(NOT_REGISTERED.into()))?;
    login_response(&state, &user).await
}

pub async fn logout(State(state): State<AppState>, headers: HeaderMap) -> AppResult<Response> {
    if let Some(token) = cookie_value(&headers, SESSION_COOKIE) {
        sessions::delete(&state.pool, &token).await?;
    }
    let cookie = session_cookie(&state.config, "", 0)?;
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}

pub async fn me(CurrentUser(user): CurrentUser) -> Json<User> {
    Json(user)
}
