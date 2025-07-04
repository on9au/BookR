//! Admin Settings handlers.

use axum::{Json, extract::State};

use crate::{
    error::{AppError, ErrorResponse},
    presentation::dto,
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/admin/settings/initialize",
    description = "Initialize admin settings",
    responses(
        (status = 200, description = "Admin settings initialized successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Settings"
)]
pub async fn initialize_settings(State(app_state): State<AppState>) -> Result<(), AppError> {
    // Initialize system settings
    app_state.settings_admin_service.initialize().await?;

    Ok(())
}

#[utoipa::path(
    get,
    path = "/admin/settings",
    description = "Get admin settings",
    responses(
        (status = 200, description = "Admin settings retrieved successfully", body = dto::AdminSettings),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Settings not found", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Settings"
)]
pub async fn get_settings(
    State(app_state): State<AppState>,
) -> Result<Json<dto::AdminSettings>, AppError> {
    // Fetch system settings
    let settings = app_state.settings_admin_service.get().await?;

    Ok(Json(settings.into()))
}

#[utoipa::path(
    put,
    path = "/admin/settings",
    description = "Update admin settings",
    request_body = dto::AdminSettings,
    responses(
        (status = 200, description = "Admin settings updated successfully"),
        (status = 400, description = "Invalid settings data", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Settings not found", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Settings"
)]
pub async fn update_settings(
    State(app_state): State<AppState>,
    Json(update_settings): Json<dto::AdminSettings>,
) -> Result<(), AppError> {
    // Update system settings
    app_state
        .settings_admin_service
        .update(update_settings.into())
        .await?;

    Ok(())
}
