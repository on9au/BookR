//! Auth handlers.

use axum::{Json, http::StatusCode};

use crate::{
    application::AuthSession,
    error::{AppError, AuthServiceError, ErrorResponse},
    presentation::dto,
};

#[utoipa::path(
    post,
    path = "/auth/login",
    description = "User login endpoint",
    request_body = dto::AuthCredentials,
    responses(
        (status = 200, description = "Login successful"),
        (status = 401, description = "Invalid credentials", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "Auth"
)]
pub async fn login(
    mut auth_session: AuthSession,
    Json(payload): Json<dto::AuthCredentials>,
) -> Result<StatusCode, AppError> {
    // Authenticate the user
    let user = match auth_session.authenticate(payload.into()).await {
        Ok(Some(user)) => user,
        Ok(None) => return Err(AppError::Auth(AuthServiceError::InvalidCredentials)),
        Err(axum_login::Error::Backend(e)) => return Err(AppError::Auth(e)),
        Err(axum_login::Error::Session(e)) => {
            return Err(AppError::Internal(e.into()));
        }
    };

    // Log the user in
    match auth_session.login(&user).await {
        Ok(()) => Ok(StatusCode::OK),
        Err(axum_login::Error::Backend(e)) => Err(AppError::Auth(e)),
        Err(axum_login::Error::Session(e)) => Err(AppError::Internal(e.into())),
    }
}
