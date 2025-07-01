//! Admin User handlers

use axum::{
    Json,
    extract::{Path, State},
};

use crate::{
    domain,
    error::{AdminServiceError, AppError, ErrorResponse},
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
    State(app_state): State<AppState>,
) -> Result<Json<Vec<dto::User>>, AppError> {
    // Fetch all users
    let users = app_state.user_admin_service.get_all_users().await?;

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
    Path(id): Path<String>,
    State(app_state): State<AppState>,
) -> Result<Json<dto::User>, AppError> {
    // Fetch user by ID
    let user = app_state
        .user_admin_service
        .get_user_by_id(id.clone().into())
        .await?
        .ok_or(AppError::Admin(AdminServiceError::UserNotFound(id.into())))?;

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
    State(app_state): State<AppState>,
    Json(create_user): Json<dto::CreateUserAdmin>,
) -> Result<Json<dto::User>, AppError> {
    let create_user: domain::CreateUser = create_user
        .try_into()
        .map_err(|e| AppError::Admin(AdminServiceError::PasswordSetError(e)))?;

    // Create a new user
    let user = app_state
        .user_admin_service
        .create_user(create_user)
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
    Path(id): Path<String>,
    State(app_state): State<AppState>,
    Json(user): Json<dto::ModifyUserAdmin>,
) -> Result<(), AppError> {
    // Get the user by ID
    let mut current_user = app_state
        .user_admin_service
        .get_user_by_id(id.clone().into())
        .await?
        .ok_or(AppError::Admin(AdminServiceError::UserNotFound(id.into())))?;

    current_user.name = user.name.unwrap_or(current_user.name);
    current_user.role = match user.role {
        Some(role) => role.into(),
        None => current_user.role,
    };

    if let Some(modified_password) = user.password {
        current_user
            .set_password(modified_password)
            .map_err(|e| AppError::Admin(AdminServiceError::PasswordSetError(e)))?;
    }

    // Save the updated user
    app_state.user_admin_service.save_user(current_user).await?;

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
    Path(id): Path<String>,
    State(app_state): State<AppState>,
) -> Result<(), AppError> {
    // Delete a user
    app_state.user_admin_service.delete_user(id.into()).await?;

    Ok(())
}
