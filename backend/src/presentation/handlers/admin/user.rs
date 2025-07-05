//! Admin User handlers

use axum::{
    Json,
    extract::{Path, State},
};

use crate::{
    application::{AuthSession, AuthSessionExt},
    domain,
    error::{AppError, ErrorResponse},
    presentation::dto,
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/admin/users",
    description = "Get all users",
    responses(
        (status = 200, description = "List of users", body = [dto::User]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - User"
)]
pub async fn get_users(
    auth_session: AuthSession,
    State(app_state): State<AppState>,
) -> Result<Json<Vec<dto::User>>, AppError> {
    let user = auth_session.require_admin()?;

    // Fetch all users
    let users = app_state.user_service.get_all_users(user).await?;

    Ok(Json(users.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    get,
    path = "/admin/users/{id}",
    description = "Get user by ID",
    params(
        ("id" = String, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User found", body = dto::User),
        (status = 404, description = "User not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - User"
)]
pub async fn get_user_by_id(
    auth_session: AuthSession,
    Path(id): Path<String>,
    State(app_state): State<AppState>,
) -> Result<Json<dto::User>, AppError> {
    let current_user = auth_session.require_admin()?;

    // Fetch user by ID
    let user = app_state
        .user_service
        .get_user_by_id(current_user, id.clone().into())
        .await?;

    Ok(Json(user.into()))
}

#[utoipa::path(
    post,
    path = "/admin/users",
    description = "Create a new user",
    request_body = dto::CreateUserAdmin,
    responses(
        (status = 201, description = "User created successfully", body = dto::User),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 409, description = "Conflict", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - User"
)]
pub async fn create_user(
    auth_session: AuthSession,
    State(app_state): State<AppState>,
    Json(create_user): Json<dto::CreateUserAdmin>,
) -> Result<Json<dto::User>, AppError> {
    let current_user = auth_session.require_admin()?;

    let create_user: domain::CreateUser = create_user.try_into().map_err(AppError::SetPassword)?;

    // Create a new user
    let user = app_state
        .user_service
        .create_user(current_user, create_user)
        .await?;

    Ok(Json(user.into()))
}

#[utoipa::path(
    put,
    path = "/admin/users/{id}",
    description = "Modify an existing user",
    params(
        ("id" = String, Path, description = "User ID")
    ),
    request_body = dto::ModifyUserAdmin,
    responses(
        (status = 200, description = "User modified successfully"),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 404, description = "User not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 409, description = "Conflict, password policy error.", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - User"
)]
pub async fn modify_user(
    auth_session: AuthSession,
    Path(id): Path<String>,
    State(app_state): State<AppState>,
    Json(user): Json<dto::ModifyUserAdmin>,
) -> Result<(), AppError> {
    let logged_in_user = auth_session.require_admin()?;

    // Get the user by ID
    let mut mutated_user = app_state
        .user_service
        .get_user_by_id(logged_in_user, id.clone().into())
        .await?;

    mutated_user.name = user.name.unwrap_or(mutated_user.name);
    mutated_user.role = match user.role {
        Some(role) => role.into(),
        None => mutated_user.role,
    };

    if let Some(modified_password) = user.password {
        mutated_user
            .set_password(modified_password)
            .map_err(AppError::SetPassword)?;
    }

    // Save the updated user
    app_state
        .user_service
        .save_user(logged_in_user, mutated_user)
        .await?;

    Ok(())
}

#[utoipa::path(
    delete,
    path = "/admin/users/{id}",
    description = "Delete a user",
    params(
        ("id" = String, Path, description = "User ID")
    ),
    responses(
        (status = 204, description = "User deleted successfully"),
        (status = 404, description = "User not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - User"
)]
pub async fn delete_user(
    auth_session: AuthSession,
    Path(id): Path<String>,
    State(app_state): State<AppState>,
) -> Result<(), AppError> {
    let user = auth_session.require_admin()?;

    // Delete a user
    app_state.user_service.delete_user(user, id.into()).await?;

    Ok(())
}
