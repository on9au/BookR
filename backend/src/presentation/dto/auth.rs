//! Auth DTOs.

/// Credentials which a user provides for login.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
pub struct AuthCredentials {
    /// Username for login.
    pub username: String,
    /// Password for login.
    pub password: String,
}

/// Register DTO for user registration.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
pub struct AuthRegister {
    /// Username for registration.
    pub username: String,
    /// Name for registration.
    pub name: String,
    /// Password for registration.
    pub password: String,
}
