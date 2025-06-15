//! API Docs routes.

use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use super::{auth::AuthApiDoc, health::HealthApiDoc};

/// All-encompassing API documentation structure.
#[derive(Debug, OpenApi)]
pub struct ApiDocs;

/// Create the Swagger UI for the API documentation.
#[must_use]
pub fn create_swagger_ui() -> SwaggerUi {
    // NOTE: This is where you put your API documentation together.
    let api_docs = ApiDocs::openapi()
        .merge_from(AuthApiDoc::openapi())
        .merge_from(HealthApiDoc::openapi());

    SwaggerUi::new("/docs").url("/api-docs/openapi.json", api_docs)
}
