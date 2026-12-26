use axum::Router;

use crate::state::AppState;

pub mod extract;

pub fn router(_state: &AppState) -> Router<AppState> {
    Router::new()
}
