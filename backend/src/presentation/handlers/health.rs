//! Health check handlers.

use axum::Json;

use crate::presentation::dto;

#[utoipa::path(
    get,
    path = "/healthz",
    description = "Health check endpoint",
    responses(
        (status = 200, description = "Health check response", body = dto::HealthCheckResponse)
    ),
    tag = "Health"
)]
pub async fn healthz() -> Json<dto::HealthCheckResponse> {
    Json(dto::HealthCheckResponse { status: "ok" })
}
