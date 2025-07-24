//! Booking handlers.

use std::collections::HashMap;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use crate::{
    application::AuthSession,
    domain,
    error::{AppError, ErrorResponse},
    presentation::dto::{self, PaginationParams},
    state::AppState,
    utils::{clamp_pagination, collect_unique_ids},
};

#[utoipa::path(
    get,
    path = "/bookings",
    description = "Get all bookings for the authenticated user",
    params(
        ("page" = Option<u64>, Query, description = "Page number for pagination, 1-based indexing"),
        ("per_page" = Option<u64>, Query, description = "Number of items per page, default to 10")
    ),
    responses(
        (status = 200, description = "List of bookings", body = [dto::BookingStudent]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden - user does not have permission to view bookings", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Booking"
)]
pub async fn get_bookings(
    State(app_state): State<AppState>,
    auth_session: AuthSession,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<Vec<dto::BookingStudent>>, AppError> {
    // Get the user from the session
    let user = auth_session.user.ok_or(AppError::Unauthorized)?;

    // Clamp pagination parameters
    let (per_page, offset) = clamp_pagination(&pagination);

    // Fetch bookings for the user
    let bookings = app_state
        .booking_service
        .get_user_bookings(&user, offset, per_page)
        .await?;

    // Get all room IDs referenced in the bookings
    let room_ids: Vec<domain::RoomId> = collect_unique_ids(&bookings, |b| b.room_id);

    // Create a hashmap of room IDs to rooms.
    let room_map: HashMap<domain::RoomId, domain::Room> = app_state
        .room_service
        .get_rooms_by_ids_including_deleted(&room_ids)
        .await?;

    // Get all time slot IDs referenced in the bookings
    let time_ids: Vec<domain::TimeId> = collect_unique_ids(&bookings, |b| b.time_id);

    // Create a hashmap of time slot IDs to time slots.
    let time_map: HashMap<domain::TimeId, domain::TimeSlot> = app_state
        .time_slot_service
        .get_time_slots_by_ids_including_deleted(&time_ids)
        .await?;

    // Convert domain bookings to DTOs
    let dto_bookings: Vec<dto::BookingStudent> = bookings
        .into_iter()
        .map(|booking| {
            let room = room_map
                .get(&booking.room_id)
                .ok_or(AppError::RoomNotFound)?;

            let time = time_map
                .get(&booking.time_id)
                .ok_or(AppError::TimeSlotNotFound)?;

            Ok((booking, room, time).into())
        })
        .collect::<Result<Vec<_>, AppError>>()?;

    Ok(Json(dto_bookings))
}

#[utoipa::path(
    post,
    path = "/bookings",
    description = "Create a new booking from a temporary lock and additional details for the authenticated user",
    request_body = dto::CreateBookingStudent,
    responses(
        (status = 201, description = "Booking created successfully", body = dto::BookingDetailedStudent),
        (status = 400, description = "Bad request - invalid input", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden - user does not have permission to create booking", body = ErrorResponse),
        (status = 409, description = "Conflict - booking conflict or invalid room/time", body = ErrorResponse),
        (status = 410, description = "Gone - temporary lock has expired", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Booking"
)]
pub async fn create_booking(
    auth_session: AuthSession,
    State(app_state): State<AppState>,
    Json(payload): Json<dto::CreateBookingStudent>,
) -> Result<(StatusCode, Json<dto::BookingDetailedStudent>), AppError> {
    // Get the user from the session
    let user = auth_session.user.ok_or(AppError::Unauthorized)?;

    // Create the booking
    let booking_id = app_state
        .booking_service
        .create_booking_from_lock(&user, payload.lock_id.into(), payload.details.into())
        .await?;

    // Get the booking
    let booking = app_state
        .booking_service
        .get_booking_by_id(&user, booking_id)
        .await?;

    // Fetch room and time slot details
    let room = app_state
        .room_service
        .get_room_by_id(booking.room_id)
        .await?;

    let time_slot = app_state
        .time_slot_service
        .get_time_slot_by_id(booking.time_id)
        .await?;

    // Convert domain booking to detailed DTO format
    let dto_booking: dto::BookingDetailedStudent = (booking, room, time_slot).into();

    Ok((StatusCode::CREATED, Json(dto_booking)))
}

#[utoipa::path(
    get,
    path = "/bookings/{booking_id}",
    description = "Get a specific booking by ID for the authenticated user",
    params(
        ("booking_id" = i64, Path, description = "ID of the booking to retrieve")
    ),
    responses(
        (status = 200, description = "Booking details", body = dto::BookingDetailedStudent),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden - booking does not belong to user", body = ErrorResponse),
        (status = 404, description = "Booking not found", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Booking"
)]
pub async fn get_booking(
    auth_session: AuthSession,
    Path(booking_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<Json<dto::BookingDetailedStudent>, AppError> {
    // Get the user from the session
    let user = auth_session.user.ok_or(AppError::Unauthorized)?;

    // Fetch the booking by ID
    let booking = app_state
        .booking_service
        .get_booking_by_id(&user, booking_id.into())
        .await?;

    // Fetch room and time slot details
    let room = app_state
        .room_service
        .get_room_by_id_including_deleted(booking.room_id)
        .await?;

    let time_slot = app_state
        .time_slot_service
        .get_time_slot_by_id_including_deleted(booking.time_id)
        .await?;

    // Convert domain booking to detailed DTO format
    let dto_booking: dto::BookingDetailedStudent = (booking, room, time_slot).into();

    Ok(Json(dto_booking))
}

#[utoipa::path(
    post,
    path = "/bookings/{booking_id}/cancel",
    description = "Cancel a specific booking by ID for the authenticated user",
    params(
        ("booking_id" = i64, Path, description = "ID of the booking to cancel")
    ),
    responses(
        (status = 204, description = "Booking cancelled successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden - booking does not belong to user", body = ErrorResponse),
        (status = 404, description = "Booking not found", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Booking"
)]
pub async fn cancel_booking(
    auth_session: AuthSession,
    Path(booking_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<StatusCode, AppError> {
    // Get the user from the session
    let user = auth_session.user.ok_or(AppError::Unauthorized)?;

    // Cancel the booking
    app_state
        .booking_service
        .cancel_booking(&user, booking_id.into())
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
