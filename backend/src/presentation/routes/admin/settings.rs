//! Admin Settings routes.

use axum::{
    Router,
    routing::{get, post, put},
};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::admin::settings},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        settings::get_settings,
        settings::initialize_settings,
        settings::update_settings,
    ),
    components(
        schemas(
            dto::AdminSettings,
        )
    ),
    tags(
        (name = "Admin - Settings", description = "Admin settings management")
    )
)]
pub struct AdminSettingsApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(settings::get_settings))
        .route("/initialize", post(settings::initialize_settings))
        .route("/", put(settings::update_settings))
}
