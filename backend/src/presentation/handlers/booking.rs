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
    presentation::dto::{self, OffsetPageDto},
    state::AppState,
    utils::collect_unique_ids,
};

#[utoipa::path(
    get,
    path = "/bookings",
    description = "Get all bookings for the authenticated user",
    params(dto::StudentBookingQuery),
    responses(
        (status = 200, description = "List of bookings", body = dto::OffsetPageDto<dto::BookingStudent>),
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
    Query(q): Query<dto::StudentBookingQuery>,
) -> Result<Json<dto::OffsetPageDto<dto::BookingStudent>>, AppError> {
    // Get the user from the session
    let requester = auth_session.user.ok_or(AppError::Unauthorized)?;

    let (offset, limit) = {
        let off = q.offset.unwrap_or(0);
        let lim = q.limit.unwrap_or(50).min(domain::OffsetLimit::MAX);
        (off, lim)
    };

    let filters = domain::BookingFilters {
        user_id: None,
        room_id: q.room_id.map(Into::into),
        date_from: q.date_from.map(Into::into),
        date_to: q.date_to.map(Into::into),
        created_from: q.created_from,
        created_to: q.created_to,
        updated_from: q.updated_from,
        updated_to: q.updated_to,
        status: q.status.map(Into::into),
        details_text_contains: q.details_text_contains,
        time_id: q.time_id.map(Into::into),
    };

    let sort: domain::BookingSortKey = q.sort.map_or(domain::BookingSortKey::CreatedAt, Into::into);

    let dir = q.dir.map_or(domain::SortDir::Asc, Into::into);

    let with_count = q.with_count.unwrap_or(false);

    // Fetch bookings
    let bookings = app_state
        .booking_service
        .get_my_bookings_page(
            &requester,
            filters,
            sort,
            dir,
            domain::OffsetLimit { offset, limit },
            with_count,
        )
        .await?;

    // Get all room IDs referenced in the bookings
    let room_ids: Vec<domain::RoomId> = collect_unique_ids(&bookings.items, |b| b.room_id);

    // Create a hashmap of room IDs to rooms.
    let room_map: HashMap<domain::RoomId, domain::Room> = app_state
        .room_service
        .get_rooms_by_ids_including_deleted(&room_ids)
        .await?;

    // Get all time slot IDs referenced in the bookings
    let time_ids: Vec<domain::TimeId> = collect_unique_ids(&bookings.items, |b| b.time_id);

    // Create a hashmap of time slot IDs to time slots.
    let time_map: HashMap<domain::TimeId, domain::TimeSlot> = app_state
        .time_slot_service
        .get_time_slots_by_ids_including_deleted(&time_ids)
        .await?;

    // Convert domain bookings to DTOs
    let items: Vec<dto::BookingStudent> = bookings
        .items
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

    Ok(Json(OffsetPageDto {
        items,
        total: bookings.total,
        offset: bookings.offset,
        limit: bookings.limit,
    }))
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
