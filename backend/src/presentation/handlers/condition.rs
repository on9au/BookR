//! Condition handlers.

use axum::{
    Json,
    extract::{Path, State},
};

use crate::{
    error::{AppError, ConditionServiceError, ErrorResponse},
    presentation::dto,
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/conditions",
    responses(
        (status = 200, description = "Get all conditions", body = [dto::ConditionStudent]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Condition"
)]
pub async fn get_all_conditions(
    State(app_state): State<AppState>,
) -> Result<Json<Vec<dto::ConditionStudent>>, AppError> {
    // Fetch all conditions from the service
    let conditions = app_state.condition_service.get_all_conditions().await?;

    // Convert domain conditions to DTO format
    let dto_conditions: Vec<dto::ConditionStudent> =
        conditions.into_iter().map(Into::into).collect();
    Ok(Json(dto_conditions))
}

#[utoipa::path(
    get,
    path = "/conditions/{condition_id}",
    params(
        ("condition_id" = i64, Path, description = "ID of the condition to retrieve")
    ),
    responses(
        (status = 200, description = "Get condition by ID", body = dto::ConditionStudent),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Condition not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Condition"
)]
pub async fn get_condition_by_id(
    State(app_state): State<AppState>,
    Path(condition_id): Path<i64>,
) -> Result<Json<dto::ConditionStudent>, AppError> {
    // Fetch the condition by ID
    let condition = app_state
        .condition_service
        .get_condition_by_id(condition_id.into())
        .await?
        .ok_or(AppError::Condition(
            ConditionServiceError::ConditionNotFound(condition_id.into()),
        ))?;

    // Convert domain condition to DTO format
    let dto_condition: dto::ConditionStudent = condition.into();

    Ok(Json(dto_condition))
}
