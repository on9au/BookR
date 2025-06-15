//! Auth routes.

use axum::{Router, routing::post};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::auth},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        auth::login,
    ),
    components(
        schemas(
            dto::AuthCredentials,
        )
    ),
    tags(
        (name = "Auth", description = "Authentication and Authorization")
    )
)]
pub struct AuthApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new().route("/login", post(auth::login))
}
