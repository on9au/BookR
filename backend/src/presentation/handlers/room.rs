//! Room handlers

use axum::{
    Json,
    extract::{Path, State},
};

use crate::{
    domain,
    error::{AppError, ErrorResponse, RoomServiceError},
    presentation::dto,
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/rooms",
    description = "Get all rooms",
    responses(
        (status = 200, description = "List of rooms", body = [dto::RoomStudent]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Room"
)]
pub async fn get_rooms(
    State(app_state): State<AppState>,
) -> Result<Json<Vec<dto::RoomStudent>>, AppError> {
    // Fetch all rooms
    let rooms = app_state.room_service.get_all_rooms().await?;

    Ok(Json(rooms.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    get,
    path = "/rooms/{id}",
    description = "Get a room by ID",
    params(
        ("id" = i32, Path, description = "The ID of the room to retrieve")
    ),
    responses(
        (status = 200, description = "Room details", body = dto::RoomStudent),
        (status = 404, description = "Room not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Room"
)]
pub async fn get_room_by_id(
    Path(room_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<Json<dto::RoomStudent>, AppError> {
    // Fetch room by ID
    let room: domain::Room = app_state
        .room_service
        .get_room_by_id(room_id.into())
        .await?
        .ok_or_else(|| AppError::Room(RoomServiceError::RoomNotFound(room_id.into())))?;

    Ok(Json(room.into()))
}
