//! Booking handlers.

use std::collections::{HashMap, HashSet};

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    application::AuthSession,
    domain,
    error::{AppError, BookingServiceError, ErrorResponse},
    presentation::dto::{self, BookingListStudent},
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/bookings",
    description = "Get all bookings for the authenticated user",
    responses(
        (status = 200, description = "List of bookings", body = BookingListStudent),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Booking"
)]
pub async fn get_bookings(
    State(app_state): State<AppState>,
    auth_session: AuthSession,
) -> Result<Json<dto::BookingListStudent>, AppError> {
    // Get the user ID from the session
    let user_id = auth_session.user.ok_or(AppError::Unauthorized)?;

    // Fetch bookings for the user
    let bookings = app_state
        .booking_service
        .get_user_bookings(user_id.id)
        .await?;

    // Get all room IDs referenced in the bookings
    let room_ids: Vec<domain::RoomId> = collect_unique_ids(&bookings, |b| b.room_id);

    // Create a hashmap of room IDs to room DTOs.
    let room_map: HashMap<i64, dto::RoomStudent> = app_state
        .room_service
        .get_rooms_by_ids(&room_ids)
        .await?
        .into_iter()
        .map(|(id, room)| (id.into(), room.into()))
        .collect();

    // Get all time slot IDs referenced in the bookings
    let time_ids: Vec<domain::TimeId> = collect_unique_ids(&bookings, |b| b.time_id);

    // Create a hashmap of time slot IDs to time slot DTOs.
    let time_map: HashMap<i64, dto::TimeSlotStudent> = app_state
        .time_slot_service
        .get_time_slots_by_ids(&time_ids)
        .await?
        .into_iter()
        .map(|(id, time_slot)| (id.into(), time_slot.into()))
        .collect();

    // Convert domain bookings to DTOs
    let dto_bookings: Vec<dto::BookingStudent> = bookings.into_iter().map(Into::into).collect();

    Ok(Json(dto::BookingListStudent {
        bookings: dto_bookings,
        rooms: room_map,
        times: time_map,
    }))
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
        (status = 500, description = "Internal server error", body = ErrorResponse)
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
    // Get the user ID from the session
    let user_id = auth_session.user.ok_or(AppError::Unauthorized)?.id;

    // Fetch the booking by ID
    let booking = app_state
        .booking_service
        .get_booking_by_id(user_id, domain::BookingId::from(booking_id))
        .await?
        .ok_or(AppError::Booking(BookingServiceError::BookingNotFound(
            booking_id.into(),
        )))?;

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
        (status = 500, description = "Internal server error", body = ErrorResponse)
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
    // Get the user ID from the session
    let user_id = auth_session.user.ok_or(AppError::Unauthorized)?.id;

    // Cancel the booking
    app_state
        .booking_service
        .cancel_booking(domain::BookingId::from(booking_id), user_id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Utility function to collect unique IDs from a slice of items.
///
/// # Arguments
/// - `items` - A slice of items from which to collect IDs.
/// - `get_id` - A closure that extracts the ID from each item.
///
/// # Returns
/// A vec of unique IDs.
fn collect_unique_ids<T, Id, F>(items: &[T], get_id: F) -> Vec<Id>
where
    Id: Eq + std::hash::Hash + Clone,
    F: Fn(&T) -> Id,
{
    let mut seen = HashSet::new();
    items
        .iter()
        .map(get_id)
        .filter(|id| seen.insert(id.clone()))
        .collect()
}
