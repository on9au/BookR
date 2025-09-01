//! Booking routes.

use axum::{
    Router,
    routing::{get, post},
};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::booking},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        booking::get_bookings,
        booking::get_booking,
        booking::create_booking,
        booking::cancel_booking,
    ),
    components(
        schemas(
            dto::BookingStudent,
            dto::OffsetPageDto<dto::BookingStudent>,
            dto::BookingDetailedStudent,
            dto::BookingStatus,
            dto::BookingDetails,
            dto::BookingDetailsStudent,
            dto::BookingDetailsAdminBlockout,
            dto::CreateBookingStudent,

            dto::RoomStudent,
            dto::TimeSlotStudent,

            dto::SortDir,
            dto::BookingSortKey,
        )
    ),
    tags(
        (name = "Booking", description = "Student Booking Management")
    )
)]
pub struct BookingApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(booking::get_bookings))
        .route("/{:id}", get(booking::get_booking))
        .route("/", post(booking::create_booking))
        .route("/{:id}/cancel", post(booking::cancel_booking))
}
