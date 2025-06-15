//! Root routes.

use axum::Router;
use axum_login::{AuthManagerLayer, tower_sessions::MemoryStore};

use crate::{application::AuthService, state::AppState};

use super::{auth, docs::create_swagger_ui, health};

pub fn routes(
    auth_layer: AuthManagerLayer<AuthService, MemoryStore>,
    app_state: AppState,
) -> Router {
    // Public routes
    let public_routes = Router::new()
        .nest("/auth", auth::routes())
        .nest("/healthz", health::routes());

    // Admin routes
    // TODO: Implement admin routes
    // let admin_routes =
    //     Router::new().route_layer(permission_required!(AuthService, UserRole::Admin));

    // User and Admin routes
    // TODO: Implement user and admin routes
    // let user_admin_routes = Router::new().route_layer(login_required!(AuthService));

    // Combine all routes
    Router::new()
        .merge(public_routes)
        // .merge(user_admin_routes)
        // .merge(admin_routes)
        .merge(create_swagger_ui())
        .with_state(app_state)
        .layer(auth_layer)
}
