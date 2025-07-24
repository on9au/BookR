//! Admin User DTOs.

use crate::presentation::dto::UserRole;

/// User Modify DTO for Admins
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ModifyUserAdmin {
    /// A student's full name
    pub name: Option<String>,
    /// The password as plain text to be hashed
    pub password: Option<String>,
    /// A student's role in the system
    pub role: Option<UserRole>,
}

/// User Create DTO for Admins
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserAdmin {
    /// Unique identifier for the user.
    /// String format to follow the school's user ID format.
    ///
    /// e.g. `ABC0001`
    pub id: String,
    /// A student's full name
    pub name: String,
    /// The password as plain text to be hashed
    pub password: String,
    /// A student's role in the system
    pub role: UserRole,
}
