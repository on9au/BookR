//! Availability handlers.

use axum::{
    Json,
    extract::{Query, State},
};
use chrono::NaiveDate;

use crate::{
    error::{AppError, ErrorResponse},
    presentation::dto,
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/availability/unavailable-dates",
    params(
        ("from" = NaiveDate, Query, description = "Start date in chrono::NaiveDate format"),
        ("to" = NaiveDate, Query, description = "End date in chrono::NaiveDate format")
    ),
    responses(
        (status = 200, description = "List of unavailable dates", body = [NaiveDate]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Availability"
)]
pub async fn get_unavailable_dates(
    Query(query): Query<dto::UnavailableDatesQuery>,
    State(app_state): State<AppState>,
) -> Result<Json<Vec<NaiveDate>>, AppError> {
    let unavailable_dates = app_state
        .availability_service
        .get_unavailable_dates_in_range(query.from, query.to)
        .await?;

    Ok(Json(unavailable_dates))
}

#[utoipa::path(
    get,
    path = "/availability/time-slots",
    params(
        ("date" = NaiveDate, Query, description = "Date in chrono::NaiveDate format")
    ),
    responses(
        (status = 200, description = "List of time slots and their availability", body = [dto::AvailabilityTimeSlot]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Availability"
)]
pub async fn get_available_time_slots(
    Query(date): Query<dto::AvailableTimeSlotsQuery>,
    State(app_state): State<AppState>,
) -> Result<Json<Vec<dto::AvailabilityTimeSlot>>, AppError> {
    let available_time_slots = app_state
        .availability_service
        .get_available_time_slots(date.date)
        .await?
        .into_iter()
        .map(
            |(time_slot, availability_status)| dto::AvailabilityTimeSlot {
                time_slot: time_slot.into(),
                available: availability_status.into(),
            },
        )
        .collect();

    Ok(Json(available_time_slots))
}

#[utoipa::path(
    get,
    path = "/availability/rooms",
    params(
        ("date" = NaiveDate, Query, description = "Date in chrono::NaiveDate format"),
        ("time-id" = i64, Query, description = "Time slot ID")
    ),
    responses(
        (status = 200, description = "List of rooms and their availability", body = [dto::AvailabilityRoom]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Availability"
)]
pub async fn get_available_rooms(
    Query(query): Query<dto::AvailableRoomsQuery>,
    State(app_state): State<AppState>,
) -> Result<Json<Vec<dto::AvailabilityRoom>>, AppError> {
    let available_rooms = app_state
        .availability_service
        .get_available_rooms(query.date, query.time_id.into())
        .await?
        .into_iter()
        .map(|(room, availability_status)| dto::AvailabilityRoom {
            room: room.into(),
            available: availability_status.into(),
        })
        .collect();

    Ok(Json(available_rooms))
}
