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

/// Booking domain error.
#[derive(Debug, thiserror::Error)]
pub enum BookingError {
    #[error("Invalid Status Transaction")]
    InvalidStatusTransaction,
}
