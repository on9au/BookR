//! Time Slot handlers.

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
    path = "/admin/time-slots",
    description = "Get all time slots",
    responses(
        (status = 200, description = "List of time slots", body = [dto::TimeSlotAdmin]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Time Slot"
)]
pub async fn get_time_slots(
    auth_session: AuthSession,
    State(app_state): State<AppState>,
) -> Result<Json<Vec<dto::TimeSlotAdmin>>, AppError> {
    auth_session.require_admin()?;

    // Fetch all time slots
    let time_slots = app_state.time_slot_service.get_all_time_slots().await?;

    Ok(Json(time_slots.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    post,
    path = "/admin/time-slots",
    description = "Create a new time slot",
    request_body = dto::CreateTimeSlotAdmin,
    responses(
        (status = 201, description = "Time slot created successfully"),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Time Slot"
)]
pub async fn create_time_slot(
    auth_session: AuthSession,
    State(app_state): State<AppState>,
    Json(create_data): Json<dto::CreateTimeSlotAdmin>,
) -> Result<(), AppError> {
    let user = auth_session.require_admin()?;

    // Create new time slot
    app_state
        .time_slot_service
        .create_time_slot(
            user,
            create_data.name,
            create_data.start_time,
            create_data.end_time,
            create_data.student_bookable,
        )
        .await?;

    Ok(())
}

#[utoipa::path(
    get,
    path = "/admin/time-slots/{id}",
    description = "Get a time slot by its ID",
    params(
        ("id" = i32, Path, description = "The ID of the time slot to retrieve")
    ),
    responses(
        (status = 200, description = "Time slot details", body = dto::TimeSlotAdmin),
        (status = 404, description = "Room not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Time Slot"
)]
pub async fn get_time_slot_by_id(
    auth_session: AuthSession,
    Path(time_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<Json<dto::TimeSlotAdmin>, AppError> {
    auth_session.require_admin()?;

    // Fetch room by ID
    let time_slot: domain::TimeSlot = app_state
        .time_slot_service
        .get_time_slot_by_id(time_id.into())
        .await?;

    Ok(Json(time_slot.into()))
}

#[utoipa::path(
    patch,
    path = "/admin/time-slots/{id}/student-bookable",
    description = "Update a time slot",
    params(
        ("id" = i32, Path, description = "The ID of the time slot to update")
    ),
    request_body = dto::TimeSlotAdminChangeStudentBookable,
    responses(
        (status = 200, description = "Time slot updated successfully", body = dto::TimeSlotAdmin),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Time slot not found", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Time Slot"
)]
pub async fn change_student_bookable(
    auth_session: AuthSession,
    Path(time_id): Path<i64>,
    State(app_state): State<AppState>,
    Json(update_data): Json<dto::TimeSlotAdminChangeStudentBookable>,
) -> Result<(), AppError> {
    let user = auth_session.require_user()?;

    // Update time slot
    app_state
        .time_slot_service
        .change_student_bookable_status(user, time_id.into(), update_data.student_bookable)
        .await?;

    Ok(())
}

#[utoipa::path(
    delete,
    path = "/admin/time-slots/{id}",
    description = "Delete a time slot",
    params(
        ("id" = i32, Path, description = "The ID of the time slot to delete")
    ),
    responses(
        (status = 204, description = "Time slot deleted successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Time slot not found", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Time Slot"
)]
pub async fn delete_time_slot(
    auth_session: AuthSession,
    Path(time_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<(), AppError> {
    let user = auth_session.require_admin()?;

    // Delete time slot
    app_state
        .time_slot_service
        .delete_time_slot(user, time_id.into())
        .await?;
    Ok(())
}
