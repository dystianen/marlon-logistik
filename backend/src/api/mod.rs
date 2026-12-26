use axum::{
    middleware,
    routing::{delete, get, post},
    Router,
};

use crate::state::AppState;

pub mod auth;
pub mod extract;
pub mod users;

pub fn router(state: &AppState) -> Router<AppState> {
    let mut router = Router::new()
        .route("/config", get(auth::config))
        .route("/auth/google", post(auth::google))
        .route("/auth/logout", post(auth::logout))
        .route("/me", get(auth::me))
        .route("/users", get(users::list).post(users::create))
        .route("/users/{id}", delete(users::delete));
    if state.config.dev_login {
        router = router.route("/auth/dev-login", post(auth::dev_login));
    }
    // route_layer: unmatched paths stay a plain 404 instead of hitting the 415 check.
    router.route_layer(middleware::from_fn(extract::json_only))
}
