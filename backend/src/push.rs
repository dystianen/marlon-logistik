//! Web Push delivery. Notifications are pushed to every subscribed device of
//! their user in a background task after the creating transaction commits.

use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
    time::Duration,
};

use async_trait::async_trait;
use sad_web_push::{
    ContentEncoding, HyperWebPushClient, SubscriptionInfo, VapidSignatureBuilder, WebPushClient,
    WebPushError, WebPushMessageBuilder,
};
use serde_json::json;

use crate::{domain::notifications::Notification, state::AppState};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Subscription {
    pub id: i64,
    pub user_id: i64,
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushResult {
    Ok,
    /// The push service says the subscription no longer exists (404/410).
    Gone,
    Failed,
}

#[async_trait]
pub trait PushSender: Send + Sync {
    async fn send(&self, sub: &Subscription, payload: &str) -> PushResult;
}

/// The browser-facing VAPID public key (uncompressed point, base64url) for a
/// base64url private key.
pub fn public_key_from_private(private_key: &str) -> anyhow::Result<String> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    let builder = VapidSignatureBuilder::from_base64_no_sub(private_key)
        .map_err(|e| anyhow::anyhow!("invalid VAPID_PRIVATE_KEY: {e}"))?;
    Ok(URL_SAFE_NO_PAD.encode(builder.get_public_key()))
}

/// Used when VAPID keys are not configured.
pub struct NoopPushSender;

#[async_trait]
impl PushSender for NoopPushSender {
    async fn send(&self, _: &Subscription, _: &str) -> PushResult {
        PushResult::Ok
    }
}

/// Sends through the browser vendors' push services with VAPID.
pub struct HttpPushSender {
    client: HyperWebPushClient,
    private_key: String,
    subject: String,
}

impl HttpPushSender {
    pub fn new(private_key: &str, subject: &str) -> anyhow::Result<HttpPushSender> {
        // Fail fast on a malformed key instead of on the first push.
        VapidSignatureBuilder::from_base64_no_sub(private_key)
            .map_err(|e| anyhow::anyhow!("invalid VAPID_PRIVATE_KEY: {e}"))?;
        Ok(HttpPushSender {
            client: HyperWebPushClient::new().map_err(|e| anyhow::anyhow!("push client: {e}"))?,
            private_key: private_key.to_string(),
            subject: subject.to_string(),
        })
    }

    async fn try_send(&self, sub: &Subscription, payload: &str) -> Result<(), WebPushError> {
        let info = SubscriptionInfo::new(&sub.endpoint, &sub.p256dh, &sub.auth);
        let mut sig = VapidSignatureBuilder::from_base64(&self.private_key, &info)?;
        sig.add_claim("sub", self.subject.as_str());
        let mut builder = WebPushMessageBuilder::new(&info);
        builder.set_payload(ContentEncoding::Aes128Gcm, payload.as_bytes());
        builder.set_ttl(24 * 60 * 60);
        builder.set_vapid_signature(sig.build()?);
        self.client.send(builder.build()?).await
    }
}

#[async_trait]
impl PushSender for HttpPushSender {
    async fn send(&self, sub: &Subscription, payload: &str) -> PushResult {
        match self.try_send(sub, payload).await {
            Ok(()) => PushResult::Ok,
            Err(WebPushError::EndpointNotValid(_) | WebPushError::EndpointNotFound(_)) => {
                PushResult::Gone
            }
            Err(e) => {
                tracing::warn!(error = %e, "web push failed");
                PushResult::Failed
            }
        }
    }
}

/// Test double: records every send; endpoints marked gone answer `Gone`.
#[derive(Default)]
pub struct RecordingPushSender {
    sent: Mutex<Vec<(String, String)>>,
    gone: Mutex<HashSet<String>>,
}

impl RecordingPushSender {
    pub fn sent(&self) -> Vec<(String, String)> {
        self.sent.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn mark_gone(&self, endpoint: &str) {
        self.gone
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(endpoint.to_string());
    }

    /// Waits (up to 2 s) until at least `n` sends were recorded; returns them.
    pub async fn wait_for(&self, n: usize) -> Vec<(String, String)> {
        for _ in 0..200 {
            if self.sent().len() >= n {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        self.sent()
    }
}

#[async_trait]
impl PushSender for RecordingPushSender {
    async fn send(&self, sub: &Subscription, payload: &str) -> PushResult {
        self.sent
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((sub.endpoint.clone(), payload.to_string()));
        if self
            .gone
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&sub.endpoint)
        {
            PushResult::Gone
        } else {
            PushResult::Ok
        }
    }
}

/// Delivers `created` in a background task; never blocks or fails the caller.
pub fn dispatch(state: &AppState, created: Vec<Notification>) {
    if created.is_empty() {
        return;
    }
    let state = state.clone();
    tokio::spawn(async move { dispatch_now(&state, created).await });
}

/// Delivers `created` to every subscription of each recipient.
/// Subscriptions the push service reports as gone are deleted.
pub async fn dispatch_now(state: &AppState, created: Vec<Notification>) {
    let users: Vec<i64> = created.iter().map(|n| n.user_id).collect();
    let subs: Vec<Subscription> = match sqlx::query_as(
        "SELECT id, user_id, endpoint, p256dh, auth FROM push_subscriptions WHERE user_id = ANY($1)",
    )
    .bind(&users)
    .fetch_all(&state.pool)
    .await
    {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!(error = %e, "loading push subscriptions failed");
            return;
        }
    };
    let sender: Arc<dyn PushSender> = state.push.clone();
    for n in &created {
        let payload =
            json!({ "title": n.title, "body": n.body, "url": n.url, "tag": format!("n{}", n.id) })
                .to_string();
        for sub in subs.iter().filter(|s| s.user_id == n.user_id) {
            if sender.send(sub, &payload).await == PushResult::Gone {
                if let Err(e) = sqlx::query("DELETE FROM push_subscriptions WHERE id = $1")
                    .bind(sub.id)
                    .execute(&state.pool)
                    .await
                {
                    tracing::warn!(error = %e, "deleting gone subscription failed");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn vapid_key_is_validated_at_startup() {
        assert!(HttpPushSender::new(
            "IQ9Ur0ykXoHS9gzfYX0aBjy9lvdrjx_PFUXmie9YRcY",
            "mailto:a@b.c"
        )
        .is_ok());
        assert!(HttpPushSender::new("not-a-key", "mailto:a@b.c").is_err());
    }

    #[test]
    fn public_key_is_derived_from_private_key() {
        // Pair made by scripts/vapid-keys.sh (openssl).
        assert_eq!(
            public_key_from_private("PvevxQZfv2G7-PUOOsaHAYJxGBDAFcGDtoJIf9TU9NY").unwrap(),
            "BChB8jn6jYWi-JJJ6c0lKPfw4Ffjmx86MowMD0o6y3N90e1A_oD6ynjkSRzrIAm_xpnBsxol136JVd2zloRRrnM"
        );
        assert!(public_key_from_private("not-a-key").is_err());
    }
}
