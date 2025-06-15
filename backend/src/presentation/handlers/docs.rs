//! API Docs handlers.

use axum::Json;
use utoipa::OpenApi;

#[derive(Debug, utoipa::OpenApi)]
#[openapi(paths(openapi_json))]
pub struct ApiDoc;

#[utoipa::path(
    get, 
    path = "/docs/openapi.json", 
    responses(
        (status = 200, description = "OpenAPI JSON document", body = ())
    ),
    tag = "Docs"
)]
pub async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}
