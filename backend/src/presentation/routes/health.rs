//! Health check routes.

use axum::Router;

use crate::presentation::handlers::health;

pub fn routes() -> Router {
    Router::new().route("/", axum::routing::get(health::healthz))
}
