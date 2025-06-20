//! Time Slot routes.

use axum::{Router, routing::get};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::time_slot},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        time_slot::get_time_slots,
        time_slot::get_time_slot_by_id,
    ),
    components(
        schemas(
            dto::TimeSlotStudent,
        )
    ),
    tags(
        (name = "Time Slot", description = "Time Slot management for students")
    )
)]
pub struct TimeSlotApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(time_slot::get_time_slots))
        .route("/{:id}", get(time_slot::get_time_slot_by_id))
}
