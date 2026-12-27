use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{config::Config, login_limit::LoginLimiter, push::PushSender, storage::Storage};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    /// Wrong-password lockout per email.
    pub login_limit: Arc<LoginLimiter>,
    /// Web Push delivery (a no-op sender when push is not configured).
    pub push: Arc<dyn PushSender>,
    /// Photo files (local folder or Cloudflare R2).
    pub storage: Arc<dyn Storage>,
    pub clock: Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>,
}

impl AppState {
    /// Today's date in Asia/Jakarta.
    pub fn today(&self) -> chrono::NaiveDate {
        crate::time::today_jakarta((self.clock)())
    }
}
