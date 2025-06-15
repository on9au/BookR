//! Root routes.

use axum::Router;

use tracing::warn;

use crate::config::GLOBAL_CONFIG;

use super::{docs::create_swagger_ui, health};

pub fn routes() -> Router {
    let router = axum::Router::new().nest("/healthz", health::routes());

    if GLOBAL_CONFIG.swagger_ui_docs {
        warn!("Swagger UI is enabled. This should not be used in production!");
        router.merge(create_swagger_ui())
    } else {
        router
    }
}
