//! Admin Room routes.

use axum::{
    Router,
    routing::{delete, get, post},
};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::admin::room},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        room::get_rooms,
        room::create_room,
        room::get_room_by_id,
        room::delete_room,
    ),
    components(
        schemas(
            dto::RoomAdmin,
            dto::CreateRoomAdmin
        )
    ),
    tags(
        (name = "Admin - Room", description = "Admin room management")
    )
)]
pub struct AdminRoomApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(room::get_rooms))
        .route("/", post(room::create_room))
        .route("/{:id}", get(room::get_room_by_id))
        .route("/{:id}", delete(room::delete_room))
}
