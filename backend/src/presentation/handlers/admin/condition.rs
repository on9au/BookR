//! Admin Condition routes.

use axum::{Json, extract::State, http::StatusCode};

use crate::{
    error::{AdminServiceError, AppError, ErrorResponse},
    presentation::dto,
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/admin/conditions",
    description = "Get all conditions",
    responses(
        (status = 200, description = "Get all conditions", body = [dto::ConditionAdmin]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Condition"
)]
pub async fn get_conditions(
    State(app_state): State<AppState>,
) -> Result<Json<Vec<dto::ConditionAdmin>>, AppError> {
    // Fetch all conditions from the service
    let conditions = app_state.condition_service.get_all_conditions().await?;

    // Convert domain conditions to DTO format
    let dto_conditions: Vec<dto::ConditionAdmin> = conditions.into_iter().map(Into::into).collect();

    Ok(Json(dto_conditions))
}

#[utoipa::path(
    post,
    path = "/admin/conditions",
    description = "Create a new condition",
    request_body = dto::CreateConditionAdmin,
    responses(
        (status = 201, description = "Condition created successfully", body = dto::ConditionAdmin),
        (status = 400, description = "Bad request - validation error", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Condition"
)]
pub async fn create_condition(
    State(app_state): State<AppState>,
    Json(create_condition): Json<dto::CreateConditionAdmin>,
) -> Result<Json<dto::ConditionAdmin>, AppError> {
    // Create a new condition using the service
    let condition_id = app_state
        .condition_admin_service
        .create_condition(create_condition.description)
        .await?;

    // Get the created condition
    let condition = app_state
        .condition_service
        .get_condition_by_id(condition_id)
        .await?
        .ok_or(AppError::Admin(AdminServiceError::ConditionNotFound(
            condition_id,
        )))?;

    Ok(Json(condition.into()))
}

#[utoipa::path(
    get,
    path = "/admin/conditions/{id}",
    description = "Get a condition by ID",
    params(
        ("id" = i64, Path, description = "ID of the condition to retrieve")
    ),
    responses(
        (status = 200, description = "Get condition by ID", body = dto::ConditionAdmin),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Condition not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Condition"
)]
pub async fn get_condition_by_id(
    State(app_state): State<AppState>,
    axum::extract::Path(condition_id): axum::extract::Path<i64>,
) -> Result<Json<dto::ConditionAdmin>, AppError> {
    // Fetch the condition by ID
    let condition = app_state
        .condition_service
        .get_condition_by_id(condition_id.into())
        .await?
        .ok_or(AppError::Admin(AdminServiceError::ConditionNotFound(
            condition_id.into(),
        )))?;

    // Convert domain condition to DTO format
    let dto_condition: dto::ConditionAdmin = condition.into();
    Ok(Json(dto_condition))
}

#[utoipa::path(
    delete,
    path = "/admin/conditions/{id}",
    description = "Delete a condition by ID",
    params(
        ("id" = i64, Path, description = "ID of the condition to delete")
    ),
    responses(
        (status = 204, description = "Condition deleted successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Condition not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Condition"
)]
pub async fn delete_condition(
    State(app_state): State<AppState>,
    axum::extract::Path(condition_id): axum::extract::Path<i64>,
) -> Result<StatusCode, AppError> {
    // Delete the condition by ID
    app_state
        .condition_admin_service
        .delete_condition(condition_id.into())
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
