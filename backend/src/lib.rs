pub mod api;
pub mod config;
pub mod domain;
pub mod error;
pub mod export;
pub mod login_limit;
pub mod password;
pub mod push;
pub mod state;
pub mod storage;
pub mod time;
pub mod util;

use axum::{routing::get, Router};

use crate::state::AppState;

pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .nest("/api", api::router(&state))
        .with_state(state)
}

async fn healthz() -> &'static str {
    "ok"
}
