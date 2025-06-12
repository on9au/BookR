//! Service level errors.

use crate::domain;

use super::{BookingError, DomainError, PasswordHashError, RepositoryError};

/// Application error. Top level error type for the service and presentation layers.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Infrastructure error.
    #[error("Repository: {0}")]
    Infra(#[from] RepositoryError),

    /// Domain error.
    #[error("Domain: {0}")]
    Domain(#[from] DomainError),
}

/// Booking service error.
#[derive(Debug, thiserror::Error)]
pub enum BookingServiceError {
    /// Booking not found error.
    #[error("Booking not found: {0}")]
    BookingNotFound(domain::BookingId),

    /// Temporary lock not found error.
    #[error("Temporary lock not found: {0}")]
    TemporaryLockNotFound(domain::LockId),

    /// The temporary lock has expired.
    #[error("Temporary lock with ID {0} has expired")]
    TemporaryLockExpired(domain::LockId),

    /// Database error.
    #[error(transparent)]
    Database(#[from] RepositoryError),

    /// Booking Domain error.
    #[error(transparent)]
    Domain(#[from] BookingError),
}

/// Auth service error.
#[derive(Debug, thiserror::Error)]
pub enum AuthServiceError {
    /// Invalid credentials error.
    #[error("Invalid username or password")]
    InvalidCredentials,

    /// Database error.
    #[error(transparent)]
    Database(#[from] RepositoryError),

    /// Password hashing error.
    #[error(transparent)]
    PasswordHashing(#[from] PasswordHashError),

    /// User not found error.
    #[error("User not found: {0}")]
    UserNotFound(domain::UserId),
}
