//! Auth routes.

use axum::{
    Router,
    routing::{get, post},
};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::auth},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        auth::login,
        auth::register,
        auth::logout,
        auth::session,
    ),
    components(
        schemas(
            dto::AuthCredentials,
            dto::AuthRegister,
            dto::User,
            dto::UserRole,
        )
    ),
    tags(
        (name = "Auth", description = "Authentication and Authorization")
    )
)]
pub struct AuthApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(auth::login))
        .route("/register", post(auth::register))
        .route("/logout", post(auth::logout))
        .route("/session", get(auth::session))
}
