//! Availability routes.

use axum::{Router, routing::get};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::availability},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        availability::get_unavailable_dates,
        availability::get_available_time_slots,
        availability::get_available_rooms
    ),
    components(
        schemas(
            dto::AvailabilityStatus,
            dto::AvailabilityTimeSlot,
            dto::AvailabilityRoom,
        )
    ),
    tags(
        (name = "Availability", description = "Booking creation availability routes")
    )
)]
pub struct AvailabilityApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/unavailable-dates",
            get(availability::get_unavailable_dates),
        )
        .route("/time-slots", get(availability::get_available_time_slots))
        .route("/rooms", get(availability::get_available_rooms))
}
