//! Condition routes.

use axum::{Router, routing::get};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::condition},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        condition::get_all_conditions,
        condition::get_condition_by_id,
    ),
    components(
        schemas(
            dto::ConditionStudent,
        )
    ),
    tags(
        (name = "Condition", description = "Condition management for students")
    )
)]
pub struct ConditionApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(condition::get_all_conditions))
        .route("/{:id}", get(condition::get_condition_by_id))
}
