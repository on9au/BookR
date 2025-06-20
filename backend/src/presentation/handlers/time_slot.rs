//! Time Slot handlers.

use axum::{
    Json,
    extract::{Path, State},
};

use crate::{
    domain,
    error::{AppError, ErrorResponse, TimeSlotServiceError},
    presentation::dto,
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/time-slots",
    description = "Get all time slots",
    responses(
        (status = 200, description = "List of time slots", body = [dto::TimeSlotStudent]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Time Slot"
)]
pub async fn get_time_slots(
    State(app_state): State<AppState>,
) -> Result<Json<Vec<dto::TimeSlotStudent>>, AppError> {
    // Fetch all time slots
    let time_slots = app_state.time_slot_service.get_all_time_slots().await?;

    Ok(Json(time_slots.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    get,
    path = "/time-slots/{id}",
    description = "Get a time slot by its ID",
    params(
        ("id" = i32, Path, description = "The ID of the time slot to retrieve")
    ),
    responses(
        (status = 200, description = "Time slot details", body = dto::TimeSlotStudent),
        (status = 404, description = "Room not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Time Slot"
)]
pub async fn get_time_slot_by_id(
    Path(time_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<Json<dto::TimeSlotStudent>, AppError> {
    // Fetch room by ID
    let time_slot: domain::TimeSlot = app_state
        .time_slot_service
        .get_time_slot_by_id(time_id.into())
        .await?
        .ok_or_else(|| {
            AppError::TimeSlot(TimeSlotServiceError::TimeSlotNotFound(time_id.into()))
        })?;

    Ok(Json(time_slot.into()))
}
