use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{config::Config, google::GoogleVerifier};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    /// Google sign-in; `None` when `GOOGLE_CLIENT_ID` is not set.
    pub google: Option<Arc<dyn GoogleVerifier>>,
    pub clock: Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>,
}

impl AppState {
    /// Today's date in Asia/Jakarta.
    pub fn today(&self) -> chrono::NaiveDate {
        crate::time::today_jakarta((self.clock)())
    }
}
