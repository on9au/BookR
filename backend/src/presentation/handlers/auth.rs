//! Auth handlers.

use axum::Json;

use crate::dto;

#[utoipa::path(
    post,
    path = "/auth/login",
    description = "User login endpoint",
    request_body = dto::AuthLoginCredentials,
    responses(
        (status = 200, description = "Login successful", body = String)
    ),
    tag = "Auth"
)]
pub async fn login(Json(_payload): Json<dto::AuthLoginCredentials>) -> String {
    // Placeholder for actual authentication logic
    "Login successful".to_string()
}
