//! Auth handlers.

use axum::{Json, extract::State, http::StatusCode};

use crate::{
    application::AuthSession,
    error::{AppError, AuthServiceError, ErrorResponse},
    presentation::dto,
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/auth/login",
    description = "User login endpoint",
    request_body = dto::AuthCredentials,
    responses(
        (status = 200, description = "Login successful", headers(
            ("Set-Cookie" = String, description = "Session cookie named 'id' set on successful login")
        )),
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

#[utoipa::path(
    post,
    path = "/auth/register",
    description = "User registration endpoint",
    request_body = dto::AuthRegister,
    responses(
        (status = 201, description = "Registration successful. Caller will be logged in."),
        (status = 409, description = "User already exists", body = ErrorResponse),
        (status = 404, description = "User not found after creation. Try login again.", body = ErrorResponse),
        (status = 400, description = "Password Policy Violation", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "Auth"
)]
pub async fn register(
    State(app_state): State<AppState>,
    mut auth_session: AuthSession,
    Json(payload): Json<dto::AuthRegister>,
) -> Result<StatusCode, AppError> {
    // Register the user
    let user = app_state.auth_service.register_user(payload.into()).await?;

    // Log the user in
    match auth_session.login(&user).await {
        Ok(()) => Ok(StatusCode::CREATED),
        Err(axum_login::Error::Backend(e)) => Err(AppError::Auth(e)),
        Err(axum_login::Error::Session(e)) => Err(AppError::Internal(e.into())),
    }
}

#[utoipa::path(
    post,
    path = "/auth/logout",
    description = "User logout endpoint",
    responses(
        (status = 200, description = "Logout successful"),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Auth"
)]
pub async fn logout(mut auth_session: AuthSession) -> Result<StatusCode, AppError> {
    // Log the user out
    match auth_session.logout().await {
        Ok(_) => Ok(StatusCode::OK),
        Err(axum_login::Error::Backend(e)) => Err(AppError::Auth(e)),
        Err(axum_login::Error::Session(e)) => Err(AppError::Internal(e.into())),
    }
}

#[utoipa::path(
    get,
    path = "/auth/session",
    description = "Get current user session",
    responses(
        (status = 200, description = "Session retrieved successfully", body = dto::User),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Auth"
)]
#[allow(clippy::unused_async)]
pub async fn session(auth_session: AuthSession) -> Result<Json<dto::User>, AppError> {
    // Get the current user session
    auth_session
        .user
        .map_or_else(|| Err(AppError::Unauthorized), |user| Ok(Json(user.into())))
}
