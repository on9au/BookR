//! Auth DTOs.

use chrono::{DateTime, Utc};

/// Credentials which a user provides for login.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AuthCredentials {
    /// Username for login.
    pub username: String,
    /// Password for login.
    pub password: String,
}

/// Register DTO for user registration.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AuthRegister {
    /// Username for registration.
    pub username: String,
    /// Name for registration.
    pub name: String,
    /// Password for registration.
    pub password: String,
}

/// User session DTO.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct User {
    /// Unique identifier for the user.
    /// String format to follow the school's user ID format.
    ///
    /// e.g. `ABC0001`
    pub id: String,
    /// A student's full name
    pub name: String,
    /// A student's role in the system
    pub role: UserRole,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

/// User role enum DTO.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "camelCase")]
pub enum UserRole {
    /// Represents a student user
    /// with limited access to the system.
    Student,
    /// Represents an admin user
    /// with full access to the system.
    Admin,
}
