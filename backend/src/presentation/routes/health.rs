//! Health check routes.

use axum::Router;
use utoipa::OpenApi;

use crate::{dto, presentation::handlers::health};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        health::healthz,
    ),
    components(schemas(dto::HealthCheckResponse)),
    tags(
        (name = "Health", description = "Health Check")
    )
)]
pub struct HealthApiDoc;

pub fn routes() -> Router {
    Router::new().route("/", axum::routing::get(health::healthz))
}
