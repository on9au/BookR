//! Root routes.

use axum::Router;
use axum_login::{
    AuthManagerLayer, login_required, permission_required, tower_sessions::MemoryStore,
};

use crate::{application::AuthService, domain::UserRole, state::AppState};

use super::{
    admin, auth, availability, booking, condition, docs::create_swagger_ui, health, room,
    temporary_lock, time_slot,
};

/// Root routes for the application.
///
/// # Arguments
/// - `auth_layer` - The authentication layer for the application.
/// - `app_state` - The application state containing shared resources.
///
/// # Returns
/// A `Router` instance containing all the routes for the application.
pub fn routes(
    auth_layer: AuthManagerLayer<AuthService, MemoryStore>,
    app_state: AppState,
) -> Router {
    // Public routes
    let public_routes = Router::new()
        .nest("/auth", auth::routes())
        .nest("/healthz", health::routes());

    // Admin routes
    let admin_routes = Router::new()
        .nest(
            "/admin",
            Router::new()
                .nest("/bookings", admin::booking::routes())
                .nest("/conditions", admin::condition::routes())
                .nest("/rooms", admin::room::routes())
                .nest("/settings", admin::settings::routes())
                .nest("/time-slots", admin::time_slot::routes())
                .nest("/users", admin::user::routes()),
        )
        .route_layer(permission_required!(AuthService, UserRole::Admin));

    // User and Admin routes
    let protected_routes = Router::new()
        .nest("/availability", availability::routes())
        .nest("/bookings", booking::routes())
        .nest("/conditions", condition::routes())
        .nest("/rooms", room::routes())
        .nest("/time-slots", time_slot::routes())
        .nest("/temporary-locks", temporary_lock::routes())
        .route_layer(login_required!(AuthService));

    // Combine all routes
    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .merge(admin_routes)
        .merge(create_swagger_ui())
        .with_state(app_state)
        .layer(auth_layer)
}
