//! Auth DTOs.

/// Credentials which a user provides for login.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
pub struct AuthLoginCredentials {
    /// Username for login.
    pub username: String,
    /// Password for login.
    pub password: String,
}
