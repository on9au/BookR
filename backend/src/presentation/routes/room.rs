//! Room routes.

use axum::{Router, routing::get};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::room},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        room::get_rooms,
    ),
    components(
        schemas(
            dto::RoomStudent,
        )
    ),
    tags(
        (name = "Room", description = "Room management for students")
    )
)]
pub struct RoomApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new().route("/", get(room::get_rooms))
}
