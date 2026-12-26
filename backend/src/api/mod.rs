use axum::{
    middleware,
    routing::{delete, get, patch, post},
    Router,
};

use crate::state::AppState;

pub mod auth;
pub mod extract;
pub mod users;
pub mod vehicles;

pub fn router(state: &AppState) -> Router<AppState> {
    let mut router = Router::new()
        .route("/config", get(auth::config))
        .route("/auth/google", post(auth::google))
        .route("/auth/logout", post(auth::logout))
        .route("/me", get(auth::me))
        .route("/users", get(users::list).post(users::create))
        .route("/users/{id}", delete(users::delete))
        .route("/vehicles", get(vehicles::list).post(vehicles::create))
        .route(
            "/vehicles/{id}",
            get(vehicles::get)
                .patch(vehicles::update)
                .delete(vehicles::delete),
        )
        .route(
            "/vehicles/{id}/maintenances",
            post(vehicles::create_maintenance),
        )
        .route(
            "/maintenances/{id}",
            patch(vehicles::update_maintenance).delete(vehicles::delete_maintenance),
        )
        .route("/vehicles/{id}/taxes", post(vehicles::create_tax))
        .route("/taxes/due", get(vehicles::due_taxes))
        .route(
            "/taxes/{id}",
            patch(vehicles::update_tax).delete(vehicles::delete_tax),
        )
        .route("/taxes/{id}/pay", post(vehicles::pay_tax));
    if state.config.dev_login {
        router = router.route("/auth/dev-login", post(auth::dev_login));
    }
    // route_layer: unmatched paths stay a plain 404 instead of hitting the 415 check.
    router.route_layer(middleware::from_fn(extract::json_only))
}
