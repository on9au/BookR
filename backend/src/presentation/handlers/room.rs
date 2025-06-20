//! Room handlers

use axum::{Json, extract::State};

use crate::{
    error::{AppError, ErrorResponse},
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
