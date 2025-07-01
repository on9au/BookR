//! Admin User routes.

use axum::{
    Router,
    routing::{delete, get, post, put},
};
use utoipa::OpenApi;

use crate::{
    presentation::{dto, handlers::admin::user},
    state::AppState,
};

#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        user::get_users,
        user::get_user_by_id,
        user::create_user,
        user::modify_user,
        user::delete_user,
    ),
    components(
        schemas(
            dto::User,
            dto::CreateUserAdmin,
            dto::ModifyUserAdmin,
            dto::UserRole
        )
    ),
    tags(
        (name = "Admin - User", description = "Admin user management")
    )
)]
pub struct AdminUserApiDoc;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(user::get_users))
        .route("/", post(user::create_user))
        .route("/{:id}", get(user::get_user_by_id))
        .route("/{:id}", put(user::modify_user))
        .route("/{:id}", delete(user::delete_user))
}
