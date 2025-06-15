//! API Docs routes.

use axum::{Router, routing::get};

use crate::presentation::handlers::docs;

pub fn routes() -> Router {
    axum::Router::new().route("/openapi.json", get(docs::openapi_json))
}
