//! Admin Booking routes.

use axum::{
    Router,
    routing::{get, post},
};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::admin::booking},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        booking::get_bookings,
        booking::get_booking_by_id,
        booking::force_cancel_booking,
        booking::approve_booking,
        booking::reject_booking,
        booking::create_admin_blockout,
        booking::determine_blockout_availability,
    ),
    components(
        schemas(
            dto::BookingAdmin,
            dto::OffsetPageDto<dto::BookingAdmin>,
            dto::BookingDetailedAdmin,
            dto::BookingStatus,
            dto::BookingDetails,
            dto::BookingDetailsStudent,
            dto::BookingDetailsAdminBlockout,

            dto::BookingBlockoutAdminCreator,
            dto::BlockoutRecurrence,
            dto::WeekdayDto,

            dto::RoomAdmin,
            dto::TimeSlotAdmin,
            
            dto::SortDir,
            dto::BookingSortKey,
        )
    ),
    tags(
        (name = "Admin - Booking", description = "Admin booking management")
    )
)]
pub struct AdminBookingApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(booking::get_bookings))
        .route("/{:id}", get(booking::get_booking_by_id))
        .route("/{:id}/force-cancel", post(booking::force_cancel_booking))
        .route("/{:id}/approve", post(booking::approve_booking))
        .route("/{:id}/reject", post(booking::reject_booking))
        .route("/blockout", post(booking::create_admin_blockout))
        .route(
            "/blockout/availability",
            post(booking::determine_blockout_availability),
        )
}
