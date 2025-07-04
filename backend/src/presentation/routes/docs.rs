//! API Docs routes.

use utoipa::{
    Modify, OpenApi,
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
};
use utoipa_swagger_ui::SwaggerUi;

use super::{
    admin::{
        booking::AdminBookingApiDoc, condition::AdminConditionApiDoc, room::AdminRoomApiDoc,
        settings::AdminSettingsApiDoc, time_slot::AdminTimeSlotApiDoc, user::AdminUserApiDoc,
    },
    auth::AuthApiDoc,
    availability::AvailabilityApiDoc,
    booking::BookingApiDoc,
    condition::ConditionApiDoc,
    health::HealthApiDoc,
    room::RoomApiDoc,
    temporary_lock::TemporaryLockApiDoc,
    time_slot::TimeSlotApiDoc,
};

/// All-encompassing API documentation structure.
#[derive(Debug, OpenApi)]
#[openapi(
    modifiers(&SecurityAddon),
)]
pub struct ApiDocs;

/// Generate the `OpenAPI` documentation for the API.
///
/// NOTE: This is where you merge the individual API documentation modules
#[must_use]
pub fn openapi() -> utoipa::openapi::OpenApi {
    ApiDocs::openapi()
        // Admin
        .merge_from(AdminBookingApiDoc::openapi())
        .merge_from(AdminConditionApiDoc::openapi())
        .merge_from(AdminRoomApiDoc::openapi())
        .merge_from(AdminSettingsApiDoc::openapi())
        .merge_from(AdminTimeSlotApiDoc::openapi())
        .merge_from(AdminUserApiDoc::openapi())
        // Non-Admin
        .merge_from(AuthApiDoc::openapi())
        .merge_from(AvailabilityApiDoc::openapi())
        .merge_from(BookingApiDoc::openapi())
        .merge_from(ConditionApiDoc::openapi())
        .merge_from(HealthApiDoc::openapi())
        .merge_from(RoomApiDoc::openapi())
        .merge_from(TimeSlotApiDoc::openapi())
        .merge_from(TemporaryLockApiDoc::openapi())
}

/// Create the Swagger UI for the API documentation.
#[must_use]
pub fn create_swagger_ui() -> SwaggerUi {
    SwaggerUi::new("/docs").url("/api-docs/openapi.json", openapi())
}

/// Addon to add session cookie security scheme to the `OpenAPI` documentation.
#[derive(Debug)]
pub struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.as_mut().unwrap();
        components.add_security_scheme(
            "session_cookie",
            SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new("id"))),
        );
    }
}
