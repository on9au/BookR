//! Admin Room handlers

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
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
    path = "/admin/rooms",
    description = "Get all rooms",
    responses(
        (status = 200, description = "List of rooms", body = [dto::RoomAdmin]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Room"
)]
pub async fn get_rooms(
    auth_session: AuthSession,
    State(app_state): State<AppState>,
) -> Result<Json<Vec<dto::RoomAdmin>>, AppError> {
    auth_session.require_admin()?;

    // Fetch all rooms
    let rooms = app_state.room_service.get_all_rooms().await?;

    Ok(Json(rooms.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    post,
    path = "/admin/rooms",
    description = "Create a new room",
    request_body = dto::CreateRoomAdmin,
    responses(
        (status = 201, description = "Room created successfully", body = dto::RoomAdmin),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Room"
)]
pub async fn create_room(
    auth_session: AuthSession,
    State(app_state): State<AppState>,
    Json(create_room): Json<dto::CreateRoomAdmin>,
) -> Result<Json<dto::RoomAdmin>, AppError> {
    let user = auth_session.require_admin()?;

    // Create a new room
    let room: domain::RoomId = app_state
        .room_service
        .create_room(user, create_room.name)
        .await?;

    // Fetch the created room details
    let room: domain::Room = app_state.room_service.get_room_by_id(room).await?;

    Ok(Json(room.into()))
}

#[utoipa::path(
    get,
    path = "/admin/rooms/{id}",
    description = "Get a room by ID",
    params(
        ("id" = i64, Path, description = "The ID of the room to retrieve")
    ),
    responses(
        (status = 200, description = "Room details", body = dto::RoomAdmin),
        (status = 404, description = "Room not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Room"
)]
pub async fn get_room_by_id(
    auth_session: AuthSession,
    Path(room_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<Json<dto::RoomAdmin>, AppError> {
    auth_session.require_admin()?;

    // Fetch room by ID
    let room: domain::Room = app_state
        .room_service
        .get_room_by_id(room_id.into())
        .await?;

    Ok(Json(room.into()))
}

#[utoipa::path(
    delete,
    path = "/admin/rooms/{id}",
    description = "Delete a room by ID",
    params(
        ("id" = i64, Path, description = "The ID of the room to delete")
    ),
    responses(
        (status = 204, description = "Room deleted successfully"),
        (status = 404, description = "Room not found", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Room"
)]
pub async fn delete_room(
    auth_session: AuthSession,
    Path(room_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<StatusCode, AppError> {
    let user = auth_session.require_admin()?;

    // Delete room by ID
    app_state
        .room_service
        .delete_room(user, room_id.into())
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
