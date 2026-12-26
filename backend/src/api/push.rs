use axum::{extract::State, http::StatusCode, Json};
use serde::Deserialize;
use serde_json::{json, Value};

use super::extract::{ApiJson, CurrentUser};
use crate::{
    error::{required, AppResult},
    state::AppState,
};

/// The VAPID public key browsers need to subscribe; `null` when push is off.
pub async fn key(State(state): State<AppState>) -> Json<Value> {
    let enabled = state.config.vapid_private_key.is_some() && state.config.vapid_subject.is_some();
    let key = state.config.vapid_public_key.clone().filter(|_| enabled);
    Json(json!({ "publicKey": key }))
}

#[derive(Deserialize)]
pub struct Keys {
    p256dh: String,
    auth: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscribeBody {
    endpoint: String,
    keys: Keys,
    user_agent: Option<String>,
}

/// Saves a device subscription; an endpoint already known moves to the current user.
pub async fn subscribe(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    ApiJson(body): ApiJson<SubscribeBody>,
) -> AppResult<StatusCode> {
    let endpoint = required(&body.endpoint, "Endpoint wajib diisi")?;
    if !is_push_service(&endpoint) {
        return Err(crate::error::validation("Endpoint push tidak valid"));
    }
    sqlx::query(
        "INSERT INTO push_subscriptions (user_id, endpoint, p256dh, auth, user_agent) \
         VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (endpoint) DO UPDATE SET user_id = EXCLUDED.user_id, p256dh = EXCLUDED.p256dh, \
           auth = EXCLUDED.auth, user_agent = EXCLUDED.user_agent",
    )
    .bind(me.id)
    .bind(endpoint)
    .bind(required(&body.keys.p256dh, "Kunci p256dh wajib diisi")?)
    .bind(required(&body.keys.auth, "Kunci auth wajib diisi")?)
    .bind(body.user_agent)
    .execute(&state.pool)
    .await?;
    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
pub struct UnsubscribeBody {
    endpoint: String,
}

pub async fn unsubscribe(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    ApiJson(body): ApiJson<UnsubscribeBody>,
) -> AppResult<StatusCode> {
    sqlx::query("DELETE FROM push_subscriptions WHERE endpoint = $1 AND user_id = $2")
        .bind(body.endpoint)
        .bind(me.id)
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Hosts of the browser vendors' push services. Anything else is refused so the
/// server never posts to arbitrary (e.g. internal) addresses.
const EXACT_HOSTS: [&str; 2] = ["fcm.googleapis.com", "web.push.apple.com"];
const HOST_SUFFIXES: [&str; 3] = [
    ".push.services.mozilla.com",
    ".notify.windows.com",
    ".push.apple.com",
];

fn is_push_service(endpoint: &str) -> bool {
    let Some(rest) = endpoint.strip_prefix("https://") else {
        return false;
    };
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if host.contains(['@', ':']) {
        return false;
    }
    EXACT_HOSTS.contains(&host.as_str()) || HOST_SUFFIXES.iter().any(|s| host.ends_with(s))
}
