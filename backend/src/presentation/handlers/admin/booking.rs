//! Admin Booking handlers.

use std::collections::HashMap;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use crate::{
    application::{AuthSession, AuthSessionExt},
    domain,
    error::{AppError, ErrorResponse},
    presentation::dto::{self, OffsetPageDto},
    state::AppState,
    utils::collect_unique_ids,
};

#[utoipa::path(
    get,
    path = "/admin/bookings",
    params(dto::AdminBookingQuery),
    description = "Get all bookings",
    responses(
        (status = 200, description = "List of bookings", body = dto::OffsetPageDto<dto::BookingAdmin>),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn get_bookings(
    auth_session: AuthSession,
    State(app_state): State<AppState>,
    Query(q): Query<dto::AdminBookingQuery>,
) -> Result<Json<dto::OffsetPageDto<dto::BookingAdmin>>, AppError> {
    let requester = auth_session.require_admin()?;

    let (offset, limit) = {
        let off = q.offset.unwrap_or(0);
        let lim = q.limit.unwrap_or(50).min(domain::OffsetLimit::MAX);
        (off, lim)
    };

    let filters = domain::BookingFilters {
        user_id: q.user_id.map(Into::into),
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
        .get_all_bookings_admin_page(
            requester,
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
    let items: Vec<dto::BookingAdmin> = bookings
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
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn get_booking_by_id(
    auth_session: AuthSession,
    Path(booking_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<Json<dto::BookingDetailedAdmin>, AppError> {
    let user = auth_session.require_admin()?;

    // Fetch the booking by ID
    let booking = app_state
        .booking_service
        .get_booking_by_id(user, booking_id.into())
        .await?;

    // Fetch user details
    let booking_user = app_state
        .user_service
        .get_user_by_id(user, booking.user_id.clone())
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
    let dto_booking: dto::BookingDetailedAdmin = (booking, booking_user, room, time_slot).into();

    Ok(Json(dto_booking))
}

#[utoipa::path(
    post,
    path = "/admin/bookings/{booking_id}/force-cancel",
    description = "Force cancel a specific booking by ID",
    params(
        ("booking_id" = i64, Path, description = "ID of the booking to cancel")
    ),
    responses(
        (status = 204, description = "Booking cancelled successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Booking not found", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn force_cancel_booking(
    auth_session: AuthSession,
    Path(booking_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<StatusCode, AppError> {
    let user = auth_session.require_admin()?;

    // Cancel the booking
    app_state
        .booking_service
        .cancel_booking(user, booking_id.into())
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
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn approve_booking(
    auth_session: AuthSession,
    Path(booking_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<StatusCode, AppError> {
    let user = auth_session.require_admin()?;

    // Approve the booking
    app_state
        .booking_service
        .approve_booking(user, booking_id.into())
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
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn reject_booking(
    auth_session: AuthSession,
    Path(booking_id): Path<i64>,
    State(app_state): State<AppState>,
) -> Result<StatusCode, AppError> {
    let user = auth_session.require_admin()?;

    // Reject the booking
    app_state
        .booking_service
        .reject_booking(user, booking_id.into())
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
        (status = 500, description = "Internal server error")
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
    let user = auth_session.require_admin()?;

    let ids = app_state
        .booking_service
        .create_admin_blockout_series(user, payload.into())
        .await?;

    Ok(Json(ids.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    post,
    path = "/admin/bookings/blockout/availability",
    description = "Determine conflicting bookings for a given blockout",
    request_body = dto::BookingBlockoutAdminCreator,
    responses(
        (status = 200, description = "List of conflicting bookings", body = [dto::BookingAdmin]),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("session_cookie" = [])
    ),
    tag = "Admin - Booking"
)]
pub async fn determine_blockout_availability(
    auth_session: AuthSession,
    State(app_state): State<AppState>,
    Json(payload): Json<dto::BookingBlockoutAdminCreator>,
) -> Result<Json<Vec<dto::BookingAdmin>>, AppError> {
    let user = auth_session.require_admin()?;

    // Detect conflicting bookings for the provided blockout payload
    let conflicting_bookings = app_state
        .booking_service
        .detect_conflicting_bookings(user, payload.into())
        .await?;

    // Get all room IDs referenced in the bookings
    let room_ids: Vec<domain::RoomId> = collect_unique_ids(&conflicting_bookings, |b| b.room_id);

    // Create a hashmap of room IDs to rooms.
    let room_map: HashMap<domain::RoomId, domain::Room> =
        app_state.room_service.get_rooms_by_ids(&room_ids).await?;

    // Get all time slot IDs referenced in the bookings
    let time_ids: Vec<domain::TimeId> = collect_unique_ids(&conflicting_bookings, |b| b.time_id);

    // Create a hashmap of time slot IDs to time slots.
    let time_map: HashMap<domain::TimeId, domain::TimeSlot> = app_state
        .time_slot_service
        .get_time_slots_by_ids(&time_ids)
        .await?;

    // Convert domain bookings to DTOs
    let dto_bookings: Vec<dto::BookingAdmin> = conflicting_bookings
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
