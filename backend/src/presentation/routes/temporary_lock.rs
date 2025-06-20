//! Temporary Lock routes.

use axum::{
    Router,
    routing::{get, post},
};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::temporary_lock},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        temporary_lock::get_temporary_lock_by_id,
        temporary_lock::create_temporary_lock,
    ),
    components(
        schemas(
            dto::TemporaryLock,
            dto::CreateTemporaryLock,
        )
    ),
    tags(
        (name = "Temporary Lock", description = "Temporary Lock management for students")
    )
)]
pub struct TemporaryLockApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(temporary_lock::get_temporary_lock_by_id))
        .route("/", post(temporary_lock::create_temporary_lock))
}
