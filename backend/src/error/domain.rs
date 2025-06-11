//! Domain level errors.

/// Domain error.
///
/// Top level error type for the domain layer.
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    /// Booking error.
    #[error(transparent)]
    Booking(#[from] BookingError),

    /// Time Slot error.
    #[error(transparent)]
    TimeSlot(#[from] TimeSlotError),

    /// Set password error.
    #[error(transparent)]
    Password(#[from] SetPasswordError),
}

/// Set Password Error.
#[derive(Debug, thiserror::Error)]
pub enum SetPasswordError {
    /// Password policy error. Transparent from `PasswordPolicyError`.
    #[error(transparent)]
    Policy(#[from] PasswordPolicyError),

    /// Password hash error. Transparent from `PasswordHashError`.
    #[error(transparent)]
    Hash(#[from] PasswordHashError),
}

/// Password Hash Value Object Error.
#[derive(Debug, thiserror::Error)]
pub enum PasswordHashError {
    /// Password hashing error.
    #[error("Password hashing error: {0}")]
    Hashing(String),
}

/// Password Policy Error.
#[derive(Debug, thiserror::Error)]
pub enum PasswordPolicyError {
    /// Weak password error.
    #[error("Password is too weak (score: {score}/4): {warning:?}, suggestions: {suggestions:?}")]
    TooWeak {
        /// zxcvbn score.
        score: u8,
        /// Warning message.
        warning: Option<zxcvbn::feedback::Warning>,
        /// Suggestions to improve the password.
        suggestions: Vec<zxcvbn::feedback::Suggestion>,
    },

    /// Internal error, unexpected condition.
    #[error("Internal error: {0}")]
    InternalError(String),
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

/// Time Slot domain error.
#[derive(Debug, thiserror::Error)]
pub enum TimeSlotError {
    /// Invalid time slot, start time must be before end time.
    #[error("Invalid Time Slot: Start time must be before end time")]
    InvalidTimeSlot,
}
