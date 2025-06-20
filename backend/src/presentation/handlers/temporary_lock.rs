//! Temporary Lock handlers

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    application::AuthSession,
    error::{AppError, ErrorResponse, TemporaryLockServiceError},
    presentation::dto,
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/temporary-locks/{id}",
    params(
        ("id" = i64, Path, description = "The ID of the temporary lock to retrieve")
    ),
    description = "Get a specific temporary lock by ID",
    responses(
        (status = 200, description = "Temporary lock details", body = dto::TemporaryLock),
        (status = 400, description = "Invalid lock ID. The lock cannot be used anymore.", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden - user does not have permission to access this lock", body = ErrorResponse),
        (status = 404, description = "Temporary lock expired or not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Temporary Lock"
)]
pub async fn get_temporary_lock_by_id(
    auth_session: AuthSession,
    Path(lock_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<Json<dto::TemporaryLock>, AppError> {
    let user_id = auth_session.user.ok_or(AppError::Unauthorized)?.id;

    // Get the temporary lock by ID
    let lock = app_state
        .temporary_lock_service
        .get_temporary_lock(lock_id.into())
        .await?
        .ok_or(AppError::Lock(TemporaryLockServiceError::NotFound(
            lock_id.into(),
        )))?;

    // Check if the user has permission to access this lock
    if lock.user_id != user_id {
        return Err(AppError::Lock(TemporaryLockServiceError::Unauthorized(
            user_id, lock.id,
        )));
    }

    // Check if expired
    if lock.has_expired() {
        return Err(AppError::Lock(TemporaryLockServiceError::Expired(
            lock_id.into(),
        )));
    }

    // Get room details
    let room = app_state
        .room_service
        .get_room_by_id(lock.room_id)
        .await?
        .ok_or(AppError::Lock(TemporaryLockServiceError::InvalidLock))?;

    let time_slot = app_state
        .time_slot_service
        .get_time_slot_by_id(lock.time_id)
        .await?
        .ok_or(AppError::Lock(TemporaryLockServiceError::InvalidLock))?;

    // Convert to DTO
    let dto_lock: dto::TemporaryLock = (lock, room, time_slot).into();

    Ok(Json(dto_lock))
}

#[utoipa::path(
    post,
    path = "/temporary-locks",
    description = "Create a temporary lock for a room booking",
    request_body = dto::CreateTemporaryLock,
    responses(
        (status = 201, description = "Temporary lock created successfully", body = dto::TemporaryLock),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 409, description = "Conflict - lock already exists or booking conflict", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Temporary Lock"
)]
pub async fn create_temporary_lock(
    auth_session: AuthSession,
    State(app_state): State<AppState>,
    Json(payload): Json<dto::CreateTemporaryLock>,
) -> Result<(StatusCode, Json<dto::TemporaryLock>), AppError> {
    let user_id = auth_session.user.ok_or(AppError::Unauthorized)?.id;

    // Create the temporary lock
    let lock = app_state
        .temporary_lock_service
        .create_temporary_lock(
            user_id,
            payload.date.into(),
            payload.time_id.into(),
            payload.room_id.into(),
        )
        .await?;

    // Get room details
    let room = app_state
        .room_service
        .get_room_by_id(lock.room_id)
        .await?
        .ok_or(AppError::Lock(TemporaryLockServiceError::InvalidLock))?;

    // Get time slot details
    let time_slot = app_state
        .time_slot_service
        .get_time_slot_by_id(lock.time_id)
        .await?
        .ok_or(AppError::Lock(TemporaryLockServiceError::InvalidLock))?;

    // Convert to DTO
    let lock: dto::TemporaryLock = (lock, room, time_slot).into();

    Ok((StatusCode::CREATED, Json(lock)))
}
