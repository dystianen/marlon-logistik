use axum::{
    extract::DefaultBodyLimit,
    middleware,
    routing::{delete, get, patch, post, put},
    Router,
};

use crate::{
    domain::{
        notifications::{self as notification_store, NewNotification, Notification},
        users::User,
    },
    error::AppResult,
    state::AppState,
};

/// Creates `n` for every user except `actor`, inside the caller's transaction.
pub(crate) async fn notify_others(
    conn: &mut sqlx::PgConnection,
    actor: &User,
    n: NewNotification,
) -> AppResult<Vec<Notification>> {
    let recipients = notification_store::all_users_except(conn, Some(actor.id)).await?;
    notification_store::create_for(conn, &recipients, &n).await
}

/// Hands notifications created by a committed transaction to push delivery.
pub fn after_commit(state: &AppState, created: Vec<Notification>) {
    crate::push::dispatch(state, created);
}

pub mod auth;
pub mod customers;
pub mod deposits;
pub mod expenses;
pub mod extract;
pub mod maintenance_photos;
pub mod notifications;
pub mod orders;
pub mod payments;
pub mod push;
pub mod receipts;
pub mod reports;
pub mod settings;
pub mod users;
pub mod vehicles;

pub fn router(state: &AppState) -> Router<AppState> {
    let mut router = Router::new()
        .route("/config", get(auth::config))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/me", get(auth::me))
        .route("/settings", get(settings::get).put(settings::put))
        .route("/audit", get(settings::audit_list))
        .route("/dashboard", get(settings::dashboard))
        .route("/dashboard/costs", get(settings::dashboard_costs))
        .route("/notifications", get(notifications::list))
        .route("/push/key", get(push::key))
        .route("/push/subscriptions", post(push::subscribe))
        .route("/push/unsubscribe", post(push::unsubscribe))
        .route("/notifications/read-all", post(notifications::read_all))
        .route("/notifications/{id}/read", post(notifications::read))
        .route("/users", get(users::list).post(users::create))
        .route("/users/{id}", delete(users::delete))
        .route("/users/{id}/password", put(users::set_password))
        .route("/users/{id}/role", put(users::set_role))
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
        .route("/vehicles/{id}/trips", post(vehicles::create_trip))
        .route(
            "/trips/{id}",
            patch(vehicles::update_trip).delete(vehicles::delete_trip),
        )
        .route("/vehicles/{id}/taxes", post(vehicles::create_tax))
        .route("/taxes/due", get(vehicles::due_taxes))
        .route(
            "/taxes/{id}",
            patch(vehicles::update_tax).delete(vehicles::delete_tax),
        )
        .route(
            "/maintenance-photos/{id}",
            get(maintenance_photos::get).delete(maintenance_photos::delete),
        )
        .route("/taxes/{id}/pay", post(vehicles::pay_tax))
        .route("/customers", get(customers::list).post(customers::create))
        .route(
            "/customers/{id}",
            patch(customers::update).delete(customers::delete),
        )
        .route(
            "/customers/{id}/deposits",
            get(deposits::list).post(deposits::create),
        )
        .route(
            "/deposits/{id}",
            patch(deposits::update).delete(deposits::delete),
        )
        .route("/orders", get(orders::list).post(orders::create))
        .route("/orders/page", get(orders::page))
        .route(
            "/orders/{id}",
            get(orders::get)
                .patch(orders::update)
                .delete(orders::delete),
        )
        .route("/orders/{id}/depart", post(orders::depart))
        .route("/orders/{id}/cancel", post(orders::cancel))
        .route(
            "/orders/{id}/receipt",
            get(receipts::get)
                .put(receipts::put)
                .delete(receipts::delete),
        )
        .route(
            "/orders/{id}/payments",
            get(payments::list).post(payments::create),
        )
        .route(
            "/payments/{id}",
            patch(payments::update).delete(payments::delete),
        )
        .route(
            "/expense-categories",
            get(expenses::categories).post(expenses::create_category),
        )
        .route(
            "/expense-categories/{id}",
            patch(expenses::rename_category).delete(expenses::delete_category),
        )
        .route("/expenses", get(expenses::list).post(expenses::create))
        .route(
            "/expenses/{id}",
            patch(expenses::update).delete(expenses::delete),
        )
        .route("/reports/profit-loss", get(reports::profit_loss))
        .route("/reports/vehicles", get(reports::vehicles))
        .route("/reports/orders", get(reports::orders))
        .route("/reports/receivables", get(reports::receivables))
        .route("/reports/spending", get(reports::spending))
        .route("/reports/yearly", get(reports::yearly))
        .route("/reports/export.xlsx", get(reports::export_xlsx))
        .route("/receivables", get(payments::receivables))
        .route(
            "/photos/{id}",
            get(receipts::get_photo).delete(receipts::delete_photo),
        );
    if state.config.dev_login {
        router = router.route("/auth/dev-login", post(auth::dev_login));
    }
    // route_layer: unmatched paths stay a plain 404 instead of hitting the 415 check.
    let json_routes = router.route_layer(middleware::from_fn(extract::json_only));
    // Raw image body; one byte over the limit so the handler can answer with its own 413.
    let limit = || DefaultBodyLimit::max(crate::domain::photos::MAX_BYTES + 1);
    let uploads = Router::new()
        .route(
            "/orders/{id}/receipt/photos",
            post(receipts::upload_photo).layer(limit()),
        )
        .route(
            "/maintenances/{id}/photos",
            post(maintenance_photos::upload).layer(limit()),
        );
    json_routes.merge(uploads)
}
