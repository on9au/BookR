//! Root routes.

use axum::Router;

use crate::state::AppState;

use super::{auth, docs::create_swagger_ui, health};

pub fn routes(app_state: AppState) -> Router {
    // Public routes
    let public_routes = Router::new()
        .nest("/auth", auth::routes())
        .nest("/healthz", health::routes());

    // Admin routes
    // TODO: Implement admin routes
    let admin_routes = Router::new();

    // User and Admin routes
    // TODO: Implement user and admin routes
    let user_admin_routes = Router::new();

    Router::new()
        .merge(public_routes)
        .merge(admin_routes)
        .merge(user_admin_routes)
        .merge(create_swagger_ui())
        .with_state(app_state)
}
