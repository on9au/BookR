//! Domain level errors.

/// Domain error.
///
/// Top level error type for the domain layer.
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    /// Booking error.
    #[error("Booking error: {0}")]
    Booking(#[from] BookingError),
}

/// Password Hash Value Object Error.
#[derive(Debug, thiserror::Error)]
pub enum PasswordHashError {
    /// Password hashing error.
    #[error("Password hashing error: {0}")]
    Hashing(String),
}

/// Booking domain error.
#[derive(Debug, thiserror::Error)]
pub enum BookingError {
    /// Invalid status transaction error.
    ///
    /// For example, when trying to approve an already approved booking.
    #[error("Invalid Status Transaction")]
    InvalidStatusTransaction,
}
