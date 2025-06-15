//! API Docs routes.

use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use super::health::HealthApiDoc;

/// Create the Swagger UI for the API documentation.
#[must_use]
pub fn create_swagger_ui() -> SwaggerUi {
    SwaggerUi::new("/docs").url("/api-docs/health/openapi.json", HealthApiDoc::openapi())
}
