//! Admin Booking handlers.

use std::collections::HashMap;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    application::AuthSession,
    domain,
    error::{AdminServiceError, AppError, ErrorResponse},
    presentation::dto,
    state::AppState,
    utils::collect_unique_ids,
};

#[utoipa::path(
    get,
    path = "/admin/bookings",
    description = "Get all bookings",
    responses(
        (status = 200, description = "List of bookings", body = dto::BookingListAdmin),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn get_bookings(
    State(app_state): State<AppState>,
) -> Result<Json<dto::BookingListAdmin>, AppError> {
    // Fetch bookings for the user
    let bookings = app_state.booking_admin_service.get_all_bookings().await?;

    // Get all room IDs referenced in the bookings
    let room_ids: Vec<domain::RoomId> = collect_unique_ids(&bookings, |b| b.room_id);

    // Create a hashmap of room IDs to room DTOs.
    let room_map: HashMap<i64, dto::RoomAdmin> = app_state
        .room_service
        .get_rooms_by_ids(&room_ids)
        .await?
        .into_iter()
        .map(|(id, room)| (id.into(), room.into()))
        .collect();

    // Get all time slot IDs referenced in the bookings
    let time_ids: Vec<domain::TimeId> = collect_unique_ids(&bookings, |b| b.time_id);

    // Create a hashmap of time slot IDs to time slot DTOs.
    let time_map: HashMap<i64, dto::TimeSlotAdmin> = app_state
        .time_slot_service
        .get_time_slots_by_ids(&time_ids)
        .await?
        .into_iter()
        .map(|(id, time_slot)| (id.into(), time_slot.into()))
        .collect();

    // Convert domain bookings to DTOs
    let dto_bookings: Vec<dto::BookingAdmin> = bookings.into_iter().map(Into::into).collect();

    Ok(Json(dto::BookingListAdmin {
        bookings: dto_bookings,
        rooms: room_map,
        times: time_map,
    }))
}

#[utoipa::path(
    get,
    path = "/admin/bookings/{booking_id}",
    description = "Get a specific booking by ID",
    params(
        ("booking_id" = i64, Path, description = "ID of the booking to retrieve")
    ),
    responses(
        (status = 200, description = "Booking details", body = dto::BookingDetailedAdmin),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Booking not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn get_booking_by_id(
    Path(booking_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<Json<dto::BookingDetailedAdmin>, AppError> {
    // Fetch the booking by ID
    let booking = app_state
        .booking_admin_service
        .get_booking_by_id(domain::BookingId::from(booking_id))
        .await?
        .ok_or(AppError::Admin(AdminServiceError::BookingNotFound(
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
    let dto_booking: dto::BookingDetailedAdmin = (booking, room, time_slot).into();

    Ok(Json(dto_booking))
}

#[utoipa::path(
    post,
    path = "/admin/bookings/{booking_id}/force_cancel",
    description = "Force cancel a specific booking by ID",
    params(
        ("booking_id" = i64, Path, description = "ID of the booking to cancel")
    ),
    responses(
        (status = 204, description = "Booking cancelled successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Booking not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn force_cancel_booking(
    Path(booking_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<StatusCode, AppError> {
    // Cancel the booking
    app_state
        .booking_admin_service
        .force_cancel_booking(booking_id.into())
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/admin/bookings/{booking_id}/approve",
    description = "Approve a specific booking by ID",
    params(
        ("booking_id" = i64, Path, description = "ID of the booking to approve")
    ),
    responses(
        (status = 204, description = "Booking approved successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Booking not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn approve_booking(
    Path(booking_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<StatusCode, AppError> {
    // Approve the booking
    app_state
        .booking_admin_service
        .approve_booking(booking_id.into())
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/admin/bookings/{booking_id}/reject",
    description = "Reject a specific booking by ID",
    params(
        ("booking_id" = i64, Path, description = "ID of the booking to reject")
    ),
    responses(
        (status = 204, description = "Booking rejected successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Booking not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn reject_booking(
    Path(booking_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<StatusCode, AppError> {
    // Reject the booking
    app_state
        .booking_admin_service
        .reject_booking(booking_id.into())
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/admin/bookings/blockout",
    description = "Create an admin blockout. NOTE: This will automatically resolve any affected bookings.",
    request_body = dto::BookingBlockoutAdminCreator,
    responses(
        (status = 200, description = "List of created blockout IDs", body = Vec<i64>),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn create_admin_blockout(
    auth_session: AuthSession,
    State(app_state): State<AppState>,
    Json(payload): Json<dto::BookingBlockoutAdminCreator>,
) -> Result<Json<Vec<i64>>, AppError> {
    let admin_id = auth_session.user.ok_or(AppError::Unauthorized)?.id;

    let ids = app_state
        .booking_admin_service
        .create_admin_blockout_series(admin_id, payload.into())
        .await?;

    Ok(Json(ids.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    post,
    path = "/admin/bookings/blockout/availability",
    description = "Determine conflicting bookings for a given blockout",
    request_body = dto::BookingBlockoutAdminCreator,
    responses(
        (status = 200, description = "List of conflicting bookings", body = dto::BookingListAdmin),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn determine_blockout_availability(
    State(app_state): State<AppState>,
    Json(payload): Json<dto::BookingBlockoutAdminCreator>,
) -> Result<Json<dto::BookingListAdmin>, AppError> {
    // Detect conflicting bookings for the provided blockout payload
    let conflicting_bookings = app_state
        .booking_admin_service
        .detect_conflicting_bookings(payload.into())
        .await?;

    // Get all room IDs referenced in the bookings
    let room_ids: Vec<domain::RoomId> = collect_unique_ids(&conflicting_bookings, |b| b.room_id);

    // Create a hashmap of room IDs to room DTOs.
    let room_map: HashMap<i64, dto::RoomAdmin> = app_state
        .room_service
        .get_rooms_by_ids(&room_ids)
        .await?
        .into_iter()
        .map(|(id, room)| (id.into(), room.into()))
        .collect();

    // Get all time slot IDs referenced in the bookings
    let time_ids: Vec<domain::TimeId> = collect_unique_ids(&conflicting_bookings, |b| b.time_id);

    // Create a hashmap of time slot IDs to time slot DTOs.
    let time_map: HashMap<i64, dto::TimeSlotAdmin> = app_state
        .time_slot_service
        .get_time_slots_by_ids(&time_ids)
        .await?
        .into_iter()
        .map(|(id, time_slot)| (id.into(), time_slot.into()))
        .collect();

    // Convert domain bookings to DTOs
    let dto_bookings: Vec<dto::BookingAdmin> =
        conflicting_bookings.into_iter().map(Into::into).collect();

    Ok(Json(dto::BookingListAdmin {
        bookings: dto_bookings,
        rooms: room_map,
        times: time_map,
    }))
}
