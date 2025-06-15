//! Root routes.

use axum::Router;

use super::{docs, health};

pub fn routes() -> Router {
    axum::Router::new()
        .nest("/healthz", health::routes())
        .nest("/docs", docs::routes())
}
