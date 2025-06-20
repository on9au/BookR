//! Time Slot handlers.

use axum::{Json, extract::State};

use crate::{
    error::{AppError, ErrorResponse},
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
