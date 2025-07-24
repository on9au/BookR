//! Health check DTOs.

/// Health check response.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HealthCheckResponse {
    /// Status of the health check.
    pub status: &'static str,
}
