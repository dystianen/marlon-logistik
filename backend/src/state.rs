use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{config::Config, google::GoogleVerifier, push::PushSender, storage::Storage};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    /// Google sign-in; `None` when `GOOGLE_CLIENT_ID` is not set.
    pub google: Option<Arc<dyn GoogleVerifier>>,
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
