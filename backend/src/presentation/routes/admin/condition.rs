//! Admin Condition routes.

use axum::{
    Router,
    routing::{delete, get, post},
};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::admin::condition},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        condition::get_conditions,
        condition::create_condition,
        condition::get_condition_by_id,
        condition::move_condition_up,
        condition::move_condition_down,
        condition::delete_condition,
    ),
    components(
        schemas(
            dto::ConditionAdmin,
            dto::CreateConditionAdmin,
        )
    ),
    tags(
        (name = "Admin - Condition", description = "Admin condition management")
    )
)]
pub struct AdminConditionApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(condition::get_conditions))
        .route("/", post(condition::create_condition))
        .route("/{:id}", get(condition::get_condition_by_id))
        .route("/{:id}/up", post(condition::move_condition_up))
        .route("/{:id}/down", post(condition::move_condition_down))
        .route("/{:id}", delete(condition::delete_condition))
}
