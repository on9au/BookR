//! Root routes.

use axum::Router;

use super::health;

pub fn routes() -> Router {
    axum::Router::new().nest("/healthz", health::routes())
}
