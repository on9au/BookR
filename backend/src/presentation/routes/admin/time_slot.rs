//! Admin Time Slot routes.

use axum::{
    Router,
    routing::{delete, get, patch, post},
};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::admin::time_slot},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        time_slot::get_time_slots,
        time_slot::get_time_slot_by_id,
        time_slot::create_time_slot,
        time_slot::change_student_bookable,
        time_slot::delete_time_slot,
    ),
    components(
        schemas(
            dto::TimeSlotAdmin,
            dto::TimeSlotAdminChangeStudentBookable,
            dto::CreateTimeSlotAdmin,
        )
    ),
    tags(
        (name = "Admin - Time Slot", description = "Time Slot management for admins")
    )
)]
pub struct AdminTimeSlotApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(time_slot::get_time_slots))
        .route("/{:id}", get(time_slot::get_time_slot_by_id))
        .route("/", post(time_slot::create_time_slot))
        .route(
            "/{:id}/student-bookable",
            patch(time_slot::change_student_bookable),
        )
        .route("/{:id}", delete(time_slot::delete_time_slot))
}
